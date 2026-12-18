# WhiteDrake Adwaita (thème Steam)

Thème Steam noir OLED basé sur [Adwaita for Steam](https://github.com/tkashkin/Adwaita-for-Steam) (tkashkin, GPL-3.0), pour [Millennium](https://steambrew.app).

## Ce qui change par rapport à Adwaita

- **Noir OLED partout** : client, Store, Community, Market, profils, pages Hardware. Les bleus deviennent gris, les dégradés vont du gris au noir.
- **Beaucoup plus fluide** : les 100 sélecteurs CSS `:has()` d'Adwaita sont neutralisés. Ouvrir 8 jeux d'affilée passait de 16,8 s de calcul de style à 0,3 s.
- **Option "Interface"** (Millennium > Themes > Adwaita > Extras > WhiteDrake) :
  - `Adwaita complet`
  - `Adwaita + page de jeu Steam` : l'interface Adwaita, mais la page des jeux de Steam de base, en noir
  - `Steam de base (noir)`
- **Jaquettes** : grandes et arrondies comme Adwaita 3.17 (6 par ligne en 1440p), ou petites (Steam actuel).
- **Volet de jeux au survol** : la liste des jeux se cache, la grille prend toute la largeur, et le volet s'ouvre quand la souris touche le bord gauche (même en plein écran).
- **Correctifs** : clics du header dans le menu Millennium, bande noire vide à droite des pages de jeu, What's New caché, icônes superposées à côté de Play.
- **Pas de mise à jour automatique** : le bloc `github` est retiré de `skin.json`, pour que Millennium n'écrase pas les modifs.

## Installation

1. Installe Millennium.
2. Ferme Steam.
3. Copie le dossier `Adwaita-for-Steam` dans `C:\Program Files (x86)\Steam\millennium\themes\`
4. Relance Steam, puis Millennium > Themes > choisis **Adwaita**.
5. Dans les réglages du thème : Color theme = OLED, Color scheme = Dark, Extras > WhiteDrake OLED = yes.

## Si Steam change ses classes (du bleu revient)

Scripts dans `WhiteDrake-Adwaita/adwaita/extras/whitedrake/tools` (Node.js, avec le debug CEF de Steam actif) : `collect.mjs`, `gen.mjs`, `nohas.mjs`. Voir `LISEZMOI.txt`.

## Licence

GPL-3.0, comme Adwaita for Steam (voir `WhiteDrake-Adwaita/LICENSE`).

## Le setup (Rust)

Code dans `setup/` : `cargo build --release` → `setup/target/release/WhiteDrake-Adwaita-Setup.exe`.
