// WhiteDrake : champ "Options de lancement" sur plusieurs lignes (Proprietes du jeu),
// repris d'Adwaita 5.0 (tkashkin/Adwaita-for-Steam, GPL-3.0). CSS : extras/whitedrake/WhiteDrake-V5.css.
// (Les barres de defilement fines de la v5 ne sont pas reprises : elles triplaient le temps de chargement.)

function observeElements(selector, onAdded, onRemoved) {
    const tracked = new Set();
    const add = el => {
        if (tracked.has(el)) return;
        tracked.add(el);
        onAdded(el);
    };
    new MutationObserver(records => {
        let removed = false;
        for (const r of records) {
            if (r.removedNodes.length) removed = true;
            for (const n of r.addedNodes) {
                if (!(n instanceof Element)) continue;
                if (n.matches(selector)) add(n);
                n.querySelectorAll(selector).forEach(add);
            }
        }
        if (removed && onRemoved) {
            for (const el of tracked) {
                if (!el.isConnected) { tracked.delete(el); onRemoved(el); }
            }
        }
    }).observe(document.body, { childList: true, subtree: true });
    document.body.querySelectorAll(selector).forEach(add);
}

// Options de lancement sur plusieurs lignes ----------
const setInputValue = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set;
const oneLine = v => v.replace(/\n/g, " ");

observeElements(".mORFK1ZCuIg- .DialogLabelledControlsSection > .GtIfhcGyDJI- + div input.DialogInput[aria-describedby]", input => {
    if (input.hidden) return;
    const textarea = Object.assign(document.createElement("textarea"), {
        className: "DialogInput adw-launch-options",
        rows: 3,
        spellcheck: input.spellcheck,
        value: input.value,
        disabled: input.disabled,
        readOnly: input.readOnly
    });
    textarea.addEventListener("input", () => {
        const value = oneLine(textarea.value);
        if (value === input.value) return;
        setInputValue.call(input, value);
        input.dispatchEvent(new Event("input", { bubbles: true }));
    });
    new MutationObserver(() => {
        if (oneLine(textarea.value) !== input.value) textarea.value = input.value;
        textarea.disabled = input.disabled;
        textarea.readOnly = input.readOnly;
    }).observe(input, { attributes: true, attributeFilter: ["value", "disabled", "readonly"] });
    input.after(textarea);
    input.hidden = true;
});
