{ printf '/*\n * WhiteDrake Web - Store + Community en noir OLED, tous les bleus -> gris\n * Charge seulement sur les pages web Steam (Patches de skin.json). Regenerer : voir LISEZMOI.txt\n */\n\n/* ===== 1. Store en noir pur ===== */\n'
cat oledstore.css; printf '\n/* ===== 2. Retouches manuelles ===== */\n'; cat manual.css
printf '\n/* ===== 3. Bleus -> gris (genere par tools/gen.mjs) ===== */\n'; tail -n +2 WhiteDrake-Web.css; } > web_final.css
node guard.mjs web_final.css
