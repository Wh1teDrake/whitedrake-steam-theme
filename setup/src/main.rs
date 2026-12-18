use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::io::{self, Cursor};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};
use std::{fs, thread};
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
use winreg::RegKey;

type Res<T> = Result<T, Box<dyn std::error::Error>>;

const UA: &str = "whitedrake-adwaita-setup";
const THEME: &str = "WhiteDrake-Adwaita";
const REPO: &str = "Wh1teDrake/whitedrake-steam-theme";
const PROTOCOL: &str = "whitedrake-update";

fn pause() {
    println!("Appuie sur Entrée pour fermer.");
    let mut s = String::new();
    let _ = io::stdin().read_line(&mut s);
}

fn find_steam() -> Res<PathBuf> {
    let mut cands: Vec<String> = Vec::new();
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    if let Ok(k) = hkcu.open_subkey(r"Software\Valve\Steam") {
        if let Ok(v) = k.get_value::<String, _>("SteamPath") {
            cands.push(v);
        }
    }
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    if let Ok(k) = hklm.open_subkey(r"SOFTWARE\WOW6432Node\Valve\Steam") {
        if let Ok(v) = k.get_value::<String, _>("InstallPath") {
            cands.push(v);
        }
    }
    cands.push(r"C:\Program Files (x86)\Steam".to_string());
    for c in cands {
        let p = PathBuf::from(c.replace('/', "\\"));
        if p.join("steam.exe").is_file() {
            return Ok(p);
        }
    }
    Err("steam.exe introuvable (Steam est-il installé ?)".into())
}

fn steam_running() -> bool {
    Command::new("tasklist")
        .args(["/FI", "IMAGENAME eq steam.exe", "/NH"])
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
            Command::new("taskkill").args(["/F", "/IM", exe]).output()?;
        }
    }
    thread::sleep(Duration::from_secs(2));
    Ok(())
}

fn download(url: &str) -> Res<Vec<u8>> {
    // curl.exe est fourni avec Windows 10/11 (TLS via Schannel).
    let out = Command::new("curl.exe")
        .args(["-L", "-sS", "-f", "-A", UA, url])
        .output()?;
    if !out.status.success() {
        return Err(format!("téléchargement échoué : {}", String::from_utf8_lossy(&out.stderr).trim()).into());
    }
    Ok(out.stdout)
}

/// Extrait le zip dans `dest`. Si `prefix` est donné, seuls les fichiers sous ce dossier sont extraits.
fn extract(data: &[u8], dest: &Path, prefix: Option<&str>) -> Res<()> {
    let mut zip = zip::ZipArchive::new(Cursor::new(data))?;
    for i in 0..zip.len() {
        let mut f = zip.by_index(i)?;
        let Some(name) = f.enclosed_name() else { continue };
        let rel = match prefix {
            Some(p) => match name.strip_prefix(p) {
                Ok(r) => r.to_path_buf(),
                Err(_) => continue,
            },
            None => name,
        };
        if rel.as_os_str().is_empty() {
            continue;
        }
        let out = dest.join(rel);
        if f.is_dir() {
            fs::create_dir_all(&out)?;
        } else {
            if let Some(parent) = out.parent() {
                fs::create_dir_all(parent)?;
            }
            io::copy(&mut f, &mut fs::File::create(&out)?)?;
        }
    }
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

/// Dernier commit de la branche main (sert de numero de version du theme).
fn latest_commit() -> Res<(String, String)> {
    let c: Value = serde_json::from_slice(&download(&format!(
        "https://api.github.com/repos/{REPO}/commits/main"
    ))?)?;
    let sha = c["sha"].as_str().ok_or("commit introuvable sur GitHub")?.to_string();
    let msg = c["commit"]["message"].as_str().unwrap_or("").lines().next().unwrap_or("").to_string();
    Ok((sha, msg))
}

/// Copie le setup dans %LOCALAPPDATA%\WhiteDrake et enregistre le lien whitedrake-update://
/// (la notification de mise a jour dans Steam l'ouvre pour relancer ce setup).
fn register_updater() -> Res<()> {
    let base = std::env::var("LOCALAPPDATA")?;
    let dir = PathBuf::from(base).join("WhiteDrake");
    fs::create_dir_all(&dir)?;
    let target = dir.join("WhiteDrake-Adwaita-Setup.exe");
    let me = std::env::current_exe()?;
    if me != target {
        fs::copy(&me, &target)?;
    }
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (k, _) = hkcu.create_subkey(format!(r"Software\Classes\{PROTOCOL}"))?;
    k.set_value("", &"URL:WhiteDrake Adwaita Update")?;
    k.set_value("URL Protocol", &"")?;
    let (cmd, _) = k.create_subkey(r"shell\open\command")?;
    cmd.set_value("", &format!("\"{}\" --update", target.display()))?;
    println!("Mises à jour automatiques activées.");
    Ok(())
}

fn install_theme(steam: &Path) -> Res<()> {
    println!("Recherche de la dernière version...");
    let (sha, msg) = latest_commit()?;
    println!("Version {} : {}", &sha[..7], msg);
    println!("Téléchargement du thème...");
    let zip = download(&format!("https://github.com/{REPO}/archive/{sha}.zip"))?;
    let prefix = format!("whitedrake-steam-theme-{sha}/{THEME}");
    let dir = steam.join("millennium").join("themes").join(THEME);
    if dir.exists() {
        // on vide l'ancien theme, mais on garde les sauvegardes locales (_backup_*)
        for e in fs::read_dir(&dir)? {
            let e = e?;
            if e.file_name().to_string_lossy().starts_with("_backup") {
                continue;
            }
            if e.file_type()?.is_dir() {
                fs::remove_dir_all(e.path())?;
            } else {
                fs::remove_file(e.path())?;
            }
        }
    }
    fs::create_dir_all(&dir)?;
    extract(&zip, &dir, Some(&prefix))?;
    fs::write(
        dir.join("wd-version.json"),
        serde_json::to_string_pretty(&json!({ "commit": sha, "message": msg }))?,
    )?;
    println!("Thème installé.");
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
