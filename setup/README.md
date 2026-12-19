# WhiteDrake Adwaita Setup

Petit installeur Windows pour le thème Steam WhiteDrake-Adwaita (Millennium).
Il ferme Steam, installe Millennium si besoin (SHA-256 vérifié), télécharge le thème,
règle la config Millennium (thème actif, options gardées si déjà choisies), puis relance Steam.

Compiler : `cargo build --release`
Résultat : `target\release\WhiteDrake-Adwaita-Setup.exe`

Mises à jour : le setup installe le plugin Millennium `whitedrake-updater` (`plugin/`). Il ne tourne qu'avec Steam.
Quand on clique « Mettre à jour » dans Steam, il télécharge le dossier du thème depuis GitHub (un zip, via `curl`),
le décompresse avec `tar` (les deux fournis par Windows) et remplace l'ancien dossier, en gardant les `_backup*`.
Aucun exe à nous n'est lancé, rien au démarrage de Windows.
