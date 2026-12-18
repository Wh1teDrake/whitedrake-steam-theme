# WhiteDrake Adwaita Setup

Petit installeur Windows pour le thème Steam WhiteDrake-Adwaita (Millennium).
Il ferme Steam, installe Millennium si besoin (SHA-256 vérifié), télécharge le thème,
règle la config Millennium (thème actif, options gardées si déjà choisies), puis relance Steam.

Compiler : `cargo build --release`
Résultat : `target\release\WhiteDrake-Adwaita-Setup.exe`

Mode `--updater` : le même exe tourne caché (aucune fenêtre) et écoute sur `127.0.0.1:47821` ; le thème l appelle pour se mettre à jour. Le setup le copie dans `%LOCALAPPDATA%\WhiteDrake`, l ajoute au démarrage Windows (clé Run) et le lance.
