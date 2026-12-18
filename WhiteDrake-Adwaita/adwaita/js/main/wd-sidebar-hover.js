// WhiteDrake : volet de jeux au survol, version robuste.
// - s'ouvre quand la souris arrive au bord gauche (EDGE px), ou sort de la fenetre par la gauche
//   (fenetre maximisee : le pixel x=0 de l'ecran n'est pas dans Steam -> l'ancien survol CSS se perdait)
// - reste ouvert tant que la souris est dans le volet (+ marge), ou qu'un champ du volet a le focus
// - se ferme apres CLOSE_DELAY ms quand la souris revient dans la grille
const EDGE = 14, MARGIN = 40, CLOSE_DELAY = 260;
const on = () => getComputedStyle(document.documentElement).getPropertyValue("--wd-sidebar-hover").trim() === "1";
const width = () => parseFloat(getComputedStyle(document.documentElement).getPropertyValue("--wd-sidebar-width")) || 320;
let open = false, timer = 0;
function set(v) {
    clearTimeout(timer); timer = 0;
    if (v === open) return;
    open = v;
    document.body.classList.toggle("wd-sb-open", v);
}
function scheduleClose() { if (!timer && open) timer = setTimeout(() => { timer = 0; if (!focusInside()) set(false); }, CLOSE_DELAY); }
function focusInside() {
    const a = document.activeElement;
    return !!(a && a !== document.body && a.getBoundingClientRect && a.getBoundingClientRect().right <= width() + 2 && a.getBoundingClientRect().left >= 0 && /INPUT|TEXTAREA/.test(a.tagName));
}
function onMove(e) {
    if (!on()) { if (open) set(false); return; }
    if (e.clientY < 46) return; // barre du haut : on ne change rien
    if (e.clientX <= EDGE) set(true);
    else if (open && e.clientX <= width() + MARGIN) { clearTimeout(timer); timer = 0; }
    else if (open) scheduleClose();
}
document.addEventListener("mousemove", onMove, { passive: true });
// sortie de la fenetre : par la gauche -> on ouvre/garde ouvert ; ailleurs -> on ne touche a rien
document.documentElement.addEventListener("mouseleave", e => {
    if (!on()) return;
    if (e.clientX <= EDGE && e.clientY > 46) set(true);
    else clearTimeout(timer), timer = 0;
});
// echap ferme le volet
document.addEventListener("keydown", e => { if (e.key === "Escape" && open) set(false); });
// marque le mode actif (pour masquer le bouton de repli d'Adwaita)
const mark = () => document.body.classList.toggle("wd-sb-hover-on", on());
mark(); setInterval(mark, 3000);
