-- WhiteDrake Updater : charge par Millennium uniquement quand Steam tourne (rien au demarrage de Windows).
-- Le theme appelle wd_update() quand on clique "Mettre a jour" : lance le setup (copie dans ce dossier)
-- en mode --update-once, sans fenetre, qui installe la derniere version du theme et renvoie un JSON.
local millennium = require("millennium")
local utils = require("utils")

function wd_update()
    local exe = millennium.steam_path() .. "\\millennium\\plugins\\whitedrake-updater\\WhiteDrake-Adwaita-Setup.exe"
    local out, status = utils.exec('""' .. exe .. '" --update-once 2>&1"')
    if out == nil or not string.find(out, "{", 1, true) then
        return '{"ok":false,"error":"assistant introuvable (' .. tostring(status) .. ')"}'
    end
    return string.sub(out, string.find(out, "{", 1, true))
end

return {
    on_load = function() millennium.ready() end,
    on_unload = function() end,
    on_frontend_loaded = function() end,
}
