// WhiteDrake : notification de mise a jour du theme (en bas a droite dans Steam).
// Compare la version installee (wd-version.json, ecrit par le setup) au dernier commit GitHub.
// "Mettre a jour" demande au plugin Millennium whitedrake-updater d'installer, puis affiche le dialogue "Restart Required" de Millennium.
const REPO = "Wh1teDrake/whitedrake-steam-theme";
const LOCAL = "https://millennium.host/v1/themes/WhiteDrake-Adwaita/wd-version.json";
const EVERY = 6 * 3600 * 1000;

async function check() {
    try {
        const local = await (await fetch(LOCAL + "?t=" + Date.now(), { cache: "no-store" })).json();
        const r = await fetch(`https://api.github.com/repos/${REPO}/commits/main`, { cache: "no-store" });
        if (!r.ok) return;
        const remote = await r.json();
        if (!local.commit || !remote.sha || remote.sha === local.commit) return;
        if (localStorage.getItem("wd-update-later") === remote.sha) return;
        show(remote.sha, (remote.commit?.message || "").split("\n")[0]);
    } catch (e) { console.warn("WhiteDrake updater:", e); }
}

function show(sha, msg) {
    if (document.getElementById("wd-update-toast")) return;
    const t = document.createElement("div");
    t.id = "wd-update-toast";
    t.innerHTML = `
      <div class="wd-u-title">Mise à jour WhiteDrake Adwaita</div>
      <div class="wd-u-msg"></div>
      <div class="wd-u-btns"><button class="wd-u-go">Mettre à jour</button><button class="wd-u-later">Plus tard</button></div>`;
    t.querySelector(".wd-u-msg").textContent = msg || "Une nouvelle version est disponible.";
    const css = document.createElement("style");
    css.textContent = `
      #wd-update-toast{position:fixed;right:20px;bottom:20px;z-index:99999;width:340px;padding:16px 18px;
        background:#0b0b0b;color:#eee;border:1px solid #2a2a2a;border-radius:12px;box-shadow:0 10px 40px rgba(0,0,0,.7);
        font:13px/1.4 var(--adw-text-font, sans-serif);animation:wdUin .22s ease-out}
      @keyframes wdUin{from{opacity:0;transform:translateY(12px)}to{opacity:1;transform:none}}
      #wd-update-toast .wd-u-title{font-weight:700;font-size:14px;margin-bottom:4px}
      #wd-update-toast .wd-u-msg{color:#aaa;margin-bottom:12px}
      #wd-update-toast .wd-u-btns{display:flex;gap:8px;justify-content:flex-end}
      #wd-update-toast button{border:0;border-radius:8px;padding:7px 14px;cursor:pointer;font:inherit;font-weight:600}
      #wd-update-toast .wd-u-go{background:#e8e8e8;color:#000}
      #wd-update-toast .wd-u-later{background:#1c1c1c;color:#ddd}`;
    document.head.appendChild(css);
    document.body.appendChild(t);
    const msgEl = t.querySelector(".wd-u-msg"), btns = t.querySelector(".wd-u-btns");
    t.querySelector(".wd-u-go").onclick = async () => {
        msgEl.textContent = "Installation de la mise à jour..."; btns.style.display = "none";
        try {
            // plugin Millennium "whitedrake-updater" (installe par le setup, ne tourne qu'avec Steam)
            // 90 s max : sans reponse (reseau, antivirus qui retient l'exe...), on passe au setup au lieu de rester bloque
            const raw = await Promise.race([
                window.opener.Millennium.callServerMethod("whitedrake-updater", "wd_update"),
                new Promise((_, no) => setTimeout(() => no(new Error("pas de reponse apres 90 s")), 90000)),
            ]);
            const r = typeof raw === "string" ? JSON.parse(raw) : raw;
            if (!r.ok) throw new Error(r.error || "echec");
            // meme dialogue que Millennium ("Restart Required" / "Restart Now") puis rechargement de l'UI comme lui
            const sj = window.opener, api = sj?.MILLENNIUM_API, L = s => sj?.LocalizationManager?.LocalizeString?.(s);
            if (api?.showModal && api?.ConfirmModal && sj.SP_REACT) {
                t.remove();
                api.showModal(sj.SP_REACT.createElement(api.ConfirmModal, {
                    strTitle: L("#Settings_RestartRequired_Title"),
                    strDescription: "WhiteDrake Adwaita : " + (msg || "nouvelle version installée.") + "\n" + L("#Settings_RestartRequired_Description"),
                    strOKButtonText: L("#Settings_RestartNow_ButtonText"),
                    onOK: () => SteamClient.Browser.RestartJSContext(),
                }), sj.PLUGIN_LIST?.core?.mainWindow, { bNeverPopOut: false });
                return;
            }
            msgEl.textContent = "Mise à jour installée. Redémarre Steam pour l'appliquer.";
            btns.innerHTML = '<button class="wd-u-go">Redémarrer Steam</button><button class="wd-u-later">Plus tard</button>';
            btns.style.display = "";
            btns.querySelector(".wd-u-go").onclick = () => SteamClient.Browser.RestartJSContext();
            btns.querySelector(".wd-u-later").onclick = () => t.remove();
        } catch (e) {
            // assistant absent, en erreur ou trop long : on telecharge le setup via le navigateur
            console.warn("WhiteDrake updater:", e);
            SteamClient.System.OpenInSystemBrowser(`https://github.com/${REPO}/releases/latest/download/WhiteDrake-Adwaita-Setup.exe`);
            msgEl.textContent = "Le setup se télécharge dans ton navigateur : ouvre-le pour mettre à jour.";
            btns.innerHTML = '<button class="wd-u-later">OK</button>'; btns.style.display = "";
            btns.querySelector(".wd-u-later").onclick = () => t.remove();
        }
    };
    t.querySelector(".wd-u-later").onclick = () => { localStorage.setItem("wd-update-later", sha); t.remove(); };
}

// uniquement dans la fenetre principale (le script est aussi injecte dans les menus/popups de Steam)
const isMain = () => document.title === "Steam" && innerWidth > 900 && innerHeight > 500;
if (isMain()) { setTimeout(check, 15000); setInterval(check, EVERY); }
window.wdCheckUpdate = check; // test manuel
