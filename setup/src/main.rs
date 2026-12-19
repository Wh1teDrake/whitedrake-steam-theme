use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::io;
use std::path::{Path, PathBuf};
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

const PLUGIN_JSON: &str = include_str!("../plugin/plugin.json");
const PLUGIN_LUA: &str = include_str!("../plugin/backend/main.lua");
const PLUGIN_JS: &str = include_str!("../plugin/index.js");
pub const PLUGIN_ID: &str = "whitedrake-updater";

/// Installe le plugin Millennium "whitedrake-updater" dans Steam\millennium\plugins, avec une copie
/// du setup a cote : il ne tourne qu'avec Steam et lance `--update-once` quand on clique "Mettre a jour".
/// Rien au demarrage de Windows, rien en arriere-plan.
fn register_updater(steam: &Path) -> Res<()> {
    // ancienne version : arrete l'assistant en fond, retire son demarrage avec Windows et ses fichiers
    let _ = nocon(Command::new("curl.exe").args(["-s", "-m", "3", "http://127.0.0.1:47821/quit"])).output();
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    if let Ok(run) = hkcu.open_subkey_with_flags(r"Software\Microsoft\Windows\CurrentVersion\Run", winreg::enums::KEY_SET_VALUE) {
        let _ = run.delete_value("WhiteDrakeUpdater");
    }
    if let Ok(ok) = hkcu.open_subkey_with_flags(r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run", winreg::enums::KEY_SET_VALUE) {
        let _ = ok.delete_value("WhiteDrakeUpdater");
    }
    let _ = hkcu.delete_subkey_all(r"Software\Classes\whitedrake-update");
    thread::sleep(Duration::from_secs(1));
    if let Ok(base) = std::env::var("LOCALAPPDATA") {
        let _ = fs::remove_dir_all(PathBuf::from(base).join("WhiteDrake"));
    }
    let plugins = steam.join("millennium").join("plugins");
    let _ = fs::remove_file(plugins.join(format!("{PLUGIN_ID}.star")));
    let dir = plugins.join(PLUGIN_ID);
    fs::create_dir_all(dir.join("backend"))?;
    fs::create_dir_all(dir.join(".millennium").join("Dist"))?;
    fs::write(dir.join("plugin.json"), PLUGIN_JSON)?;
    fs::write(dir.join("backend").join("main.lua"), PLUGIN_LUA)?;
    fs::write(dir.join(".millennium").join("Dist").join("index.js"), PLUGIN_JS)?;
    let target = dir.join("WhiteDrake-Adwaita-Setup.exe");
    let me = std::env::current_exe()?;
    if me != target {
        fs::copy(&me, &target)?;
        // fs::copy garde la marque "telecharge d'internet" : sans elle, l'exe lance cache par le plugin
        // n'est pas retenu par SmartScreen / l'antivirus
        let mut ads = target.clone().into_os_string();
        ads.push(":Zone.Identifier");
        let _ = fs::remove_file(ads);
    }
    println!("Mises à jour en un clic activées (plugin Millennium, seulement quand Steam tourne).");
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
    let plugins = child(&mut root, "plugins");
    let list = plugins.entry("enabledPlugins").or_insert_with(|| json!([]));
    if !list.is_array() {
        *list = json!([]);
    }
    if let Value::Array(a) = list {
        if !a.iter().any(|v| v == PLUGIN_ID) {
            a.push(json!(PLUGIN_ID));
        }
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
    register_updater(&steam)?;
    println!("Démarrage de Steam...");
    Command::new("explorer.exe").arg(steam.join("steam.exe")).spawn()?;
    Ok(())
}

fn main() {
    if std::env::args().any(|a| a == "--update-once") {
        updater::update_once();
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
