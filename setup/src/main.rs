use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::io;
use std::path::{Path, PathBuf};
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::time::{Duration, Instant};
use std::{fs, thread};
use winreg::enums::HKEY_CURRENT_USER;
use winreg::RegKey;

mod common;
mod updater;

use common::*;

fn pause() {
    println!("Appuie sur Entrée pour fermer.");
    let mut s = String::new();
    let _ = io::stdin().read_line(&mut s);
}

fn steam_running() -> bool {
    nocon(Command::new("tasklist").args(["/FI", "IMAGENAME eq steam.exe", "/NH"]))
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_lowercase().contains("steam.exe"))
        .unwrap_or(false)
}

fn close_steam(steam: &Path) -> Res<()> {
    if !steam_running() {
        println!("Steam est déjà fermé.");
        return Ok(());
    }
    println!("Fermeture de Steam...");
    Command::new(steam.join("steam.exe")).arg("-shutdown").status()?;
    let start = Instant::now();
    while steam_running() && start.elapsed() < Duration::from_secs(30) {
        thread::sleep(Duration::from_secs(1));
    }
    if steam_running() {
        println!("Steam ne répond pas, arrêt forcé.");
        for exe in ["steam.exe", "steamwebhelper.exe"] {
            nocon(Command::new("taskkill").args(["/F", "/IM", exe])).output()?;
        }
    }
    thread::sleep(Duration::from_secs(2));
    Ok(())
}

fn install_millennium(steam: &Path) -> Res<()> {
    println!("Millennium absent, installation...");
    let rel: Value = serde_json::from_slice(&download(
        "https://api.github.com/repos/SteamClientHomebrew/Millennium/releases/latest",
    )?)?;
    let find = |suffix: &str| -> Res<String> {
        rel["assets"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|a| a["name"].as_str().is_some_and(|n| n.ends_with(suffix)))
            .and_then(|a| a["browser_download_url"].as_str())
            .map(String::from)
            .ok_or_else(|| format!("fichier *{suffix} introuvable dans la release").into())
    };
    let zip_url = find("-windows-x86_64.zip")?;
    let sha_url = find("-windows-x86_64.sha256")?;
    println!("Téléchargement de Millennium...");
    let zip = download(&zip_url)?;
    let sha_txt = String::from_utf8_lossy(&download(&sha_url)?).into_owned();
    let expected = sha_txt.split_whitespace().next().unwrap_or("").to_lowercase();
    let actual: String = Sha256::digest(&zip).iter().map(|b| format!("{b:02x}")).collect();
    if expected != actual {
        return Err("somme SHA-256 de Millennium incorrecte, installation annulée".into());
    }
    println!("SHA-256 vérifié.");
    extract(&zip, steam, None)?;
    println!("Millennium {} installé.", rel["tag_name"].as_str().unwrap_or("?"));
    Ok(())
}

fn install_theme(steam: &Path) -> Res<()> {
    println!("Recherche de la dernière version...");
    let (sha, msg) = latest_commit()?;
    println!("Version {} : {}", &sha[..7], msg);
    println!("Téléchargement du thème...");
    install_theme_at(steam, &sha, &msg)?;
    println!("Thème installé.");
    Ok(())
}

/// Copie le setup dans %LOCALAPPDATA%\WhiteDrake, enregistre le demarrage auto
/// et lance le mini serveur local (`--updater`) que le theme appelle pour se mettre a jour.
fn register_updater() -> Res<()> {
    let base = std::env::var("LOCALAPPDATA")?;
    let dir = PathBuf::from(base).join("WhiteDrake");
    fs::create_dir_all(&dir)?;
    let target = dir.join("WhiteDrake-Adwaita-Setup.exe");
    let me = std::env::current_exe()?;
    // arrete un ancien updater en cours (libere l'exe), erreurs ignorees
    let _ = nocon(Command::new("curl.exe").args(["-s", "-m", "3", "http://127.0.0.1:47821/quit"])).output();
    thread::sleep(Duration::from_secs(1));
    if me != target {
        fs::copy(&me, &target)?;
    }
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (run, _) = hkcu.create_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run")?;
    run.set_value("WhiteDrakeUpdater", &format!("\"{}\" --updater", target.display()))?;
    let _ = hkcu.delete_subkey_all(r"Software\Classes\whitedrake-update");
    Command::new(&target)
        .arg("--updater")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .creation_flags(0x08000000 | 0x00000008)
        .spawn()?;
    println!("Mises à jour automatiques activées.");
    Ok(())
}

fn child<'a>(m: &'a mut Map<String, Value>, key: &str) -> &'a mut Map<String, Value> {
    let e = m.entry(key).or_insert_with(|| json!({}));
    if !e.is_object() {
        *e = json!({});
    }
    match e {
        Value::Object(o) => o,
        _ => unreachable!(),
    }
}

fn configure(steam: &Path) -> Res<()> {
    let path = steam.join("millennium").join("config").join("config.json");
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let text = fs::read_to_string(&path).unwrap_or_default();
    let mut root = match serde_json::from_str::<Value>(text.trim_start_matches('\u{feff}')) {
        Ok(Value::Object(m)) => m,
        _ => Map::new(),
    };
    let general = child(&mut root, "general");
    general.insert("injectCSS".into(), json!(true));
    general.insert("injectJavascript".into(), json!(true));
    let themes = child(&mut root, "themes");
    themes.insert("activeTheme".into(), json!(THEME));
    themes.insert("allowedStyles".into(), json!(true));
    themes.insert("allowedScripts".into(), json!(true));
    let cond = child(themes, "conditions");
    let old = cond.get("Adwaita-for-Steam").and_then(Value::as_object).cloned();
    let mine = child(cond, THEME);
    if let Some(old) = old {
        for (k, v) in old {
            mine.entry(k).or_insert(v);
        }
    }
    let defaults = [
        ("Color theme", "OLED"),
        ("Color scheme", "Dark"),
        ("Accent color", "System"),
        ("Font", "Adwaita"),
        ("WhiteDrake OLED", "yes"),
        ("Interface", "Adwaita + page de jeu Steam"),
        ("Volet de jeux au survol", "yes"),
        ("What's New shelf", "no"),
        ("Window controls theme", "Windows"),
        ("Window controls layout", "Windows"),
        ("Rounded corners", "yes"),
        ("Square icons in game details", "yes"),
        ("Jaquettes", "Grandes (Adwaita 3.17)"),
    ];
    for (k, v) in defaults {
        mine.entry(k).or_insert_with(|| json!(v));
    }
    fs::write(&path, serde_json::to_string_pretty(&Value::Object(root))?)?;
    println!("Configuration Millennium écrite.");
    Ok(())
}

fn run() -> Res<()> {
    let steam = find_steam()?;
    println!("Steam trouvé : {}", steam.display());
    close_steam(&steam)?;
    if steam.join("millennium").join("lib").join("millennium.dll").is_file() {
        println!("Millennium déjà installé.");
    } else {
        install_millennium(&steam)?;
    }
    install_theme(&steam)?;
    configure(&steam)?;
    register_updater()?;
    println!("Démarrage de Steam...");
    Command::new("explorer.exe").arg(steam.join("steam.exe")).spawn()?;
    Ok(())
}

fn main() {
    if std::env::args().any(|a| a == "--updater") {
        updater::serve();
        return;
    }
    match run() {
        Ok(()) => {
            println!("Installation finished!");
            pause();
        }
        Err(e) => {
            eprintln!("Erreur : {e}");
            pause();
            std::process::exit(1);
        }
    }
}
