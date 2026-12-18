use crate::common::*;
use serde_json::json;

/// `--update-once` : appele par le plugin Millennium "whitedrake-updater" quand on clique
/// "Mettre a jour" dans Steam. Installe la derniere version du theme et ecrit le resultat en JSON.
pub fn update_once() {
    let run = || -> Res<(String, String)> {
        let steam = find_steam()?;
        let (sha, msg) = latest_commit()?;
        install_theme_at(&steam, &sha, &msg)?;
        Ok((sha, msg))
    };
    let out = match run() {
        Ok((sha, msg)) => json!({ "ok": true, "commit": sha, "message": msg }),
        Err(e) => json!({ "ok": false, "error": e.to_string() }),
    };
    println!("{out}");
}
