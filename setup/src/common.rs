use serde_json::{json, Value};
use std::io::{self, Cursor};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::fs;
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
use winreg::RegKey;

pub type Res<T> = Result<T, Box<dyn std::error::Error>>;

pub const UA: &str = "whitedrake-adwaita-setup";
pub const THEME: &str = "WhiteDrake-Adwaita";
pub const REPO: &str = "Wh1teDrake/whitedrake-steam-theme";

/// CREATE_NO_WINDOW : aucun flash de console pour les processus lances.
pub fn nocon(c: &mut Command) -> &mut Command {
    c.creation_flags(0x08000000)
}

pub fn find_steam() -> Res<PathBuf> {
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

pub fn download(url: &str) -> Res<Vec<u8>> {
    // curl.exe est fourni avec Windows 10/11 (TLS via Schannel).
    // timeouts : sans eux, un reseau qui rame bloque la mise a jour pour toujours
    let out = nocon(Command::new("curl.exe").args([
        "-L", "-sS", "-f", "--connect-timeout", "15", "--max-time", "120", "-A", UA, url,
    ]))
        .output()?;
    if !out.status.success() {
        return Err(format!("téléchargement échoué : {}", String::from_utf8_lossy(&out.stderr).trim()).into());
    }
    Ok(out.stdout)
}

/// Extrait le zip dans `dest`. Si `prefix` est donné, seuls les fichiers sous ce dossier sont extraits.
pub fn extract(data: &[u8], dest: &Path, prefix: Option<&str>) -> Res<()> {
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

/// Dernier commit de la branche main (sert de numero de version du theme).
pub fn latest_commit() -> Res<(String, String)> {
    let c: Value = serde_json::from_slice(&download(&format!(
        "https://api.github.com/repos/{REPO}/commits/main"
    ))?)?;
    let sha = c["sha"].as_str().ok_or("commit introuvable sur GitHub")?.to_string();
    let msg = c["commit"]["message"].as_str().unwrap_or("").lines().next().unwrap_or("").to_string();
    Ok((sha, msg))
}

/// Remplace le contenu du theme (sauf `_backup*`) par la version `sha` et ecrit wd-version.json.
pub fn install_theme_at(steam: &Path, sha: &str, msg: &str) -> Res<()> {
    let zip = download(&format!("https://github.com/{REPO}/archive/{sha}.zip"))?;
    let prefix = format!("whitedrake-steam-theme-{sha}/{THEME}");
    let dir = theme_dir(steam);
    if dir.exists() {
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
    Ok(())
}

pub fn theme_dir(steam: &Path) -> PathBuf {
    steam.join("millennium").join("themes").join(THEME)
}
