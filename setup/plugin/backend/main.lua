-- WhiteDrake Updater : charge par Millennium uniquement quand Steam tourne (rien au demarrage de Windows).
-- Le theme appelle wd_update() quand on clique "Mettre a jour". Le plugin telecharge le dossier depuis GitHub
-- (un seul zip, avec curl), le decompresse avec tar (les deux fournis par Windows) et echange l'ancien dossier
-- WhiteDrake-Adwaita par le nouveau. Millennium coupe un appel apres 30 s : tout doit tenir dedans.
local millennium = require("millennium")
local http = require("http")
local json = require("json")
local fs = require("fs")
local utils = require("utils")

local REPO = "Wh1teDrake/whitedrake-steam-theme"
local THEME = "WhiteDrake-Adwaita"
local UA = "whitedrake-updater"

local function get(url, timeout)
    local res, err = http.get(url, { timeout = timeout, user_agent = UA })
    if not res then error("telechargement echoue : " .. tostring(err), 0) end
    if res.status ~= 200 then error("GitHub a repondu " .. tostring(res.status) .. " (" .. url .. ")", 0) end
    return res.body
end

local function update()
    local steam = millennium.steam_path()
    local theme = steam .. "\\millennium\\themes\\" .. THEME
    local work = steam .. "\\millennium\\plugins\\whitedrake-updater\\staging"

    -- 1. derniere version
    local c = json.decode(get("https://api.github.com/repos/" .. REPO .. "/commits/main", 8))
    local sha = c.sha
    local msg = ((c.commit and c.commit.message) or ""):match("^[^\n]*")

    -- 2. le dossier en un seul zip, decompresse a part (rien n'est touche si ca rate)
    fs.remove_all(work)
    fs.create_directories(work)
    -- http de Millennium s'arrete au premier octet nul (texte seulement) : le zip passe par curl et tar,
    -- tous deux fournis par Windows (signes Microsoft)
    local zip = work .. "\\theme.zip"
    local sys = (utils.getenv("SystemRoot") or "C:\\Windows") .. "\\System32\\"
    local url = "https://codeload.github.com/" .. REPO .. "/zip/" .. sha
    local out = utils.exec('""' .. sys .. 'curl.exe" -L -sS -f --connect-timeout 8 --max-time 18 -A ' .. UA
        .. ' -o "' .. zip .. '" ' .. url .. ' 2>&1"')
    if not fs.is_file(zip) then error("telechargement echoue : " .. tostring(out), 0) end
    out = utils.exec('""' .. sys .. 'tar.exe" -xf "' .. zip .. '" -C "' .. work .. '" 2>&1"')
    local new = work .. "\\whitedrake-steam-theme-" .. sha .. "\\" .. THEME
    if not fs.is_file(new .. "\\theme.json") then
        error("decompression ratee : " .. tostring(out), 0)
    end

    -- 3. echange : on vide l'ancien dossier (sauf _backup*) et on y met le nouveau contenu
    fs.create_directories(theme)
    for _, e in ipairs(fs.list(theme) or {}) do
        if e.name:sub(1, 7) ~= "_backup" then
            if e.is_directory then fs.remove_all(e.path) else fs.remove(e.path) end
        end
    end
    for _, e in ipairs(fs.list(new) or {}) do
        local ok, err = fs.rename(e.path, theme .. "\\" .. e.name, false)
        if not ok then error("remplacement impossible : " .. e.name .. " (" .. tostring(err) .. ")", 0) end
    end
    fs.remove_all(work)

    utils.write_file(theme .. "\\wd-version.json", json.encode({ commit = sha, message = msg }))
    return { ok = true, commit = sha, message = msg }
end

function wd_update()
    local ok, res = pcall(update)
    if not ok then res = { ok = false, error = tostring(res) } end
    return json.encode(res)
end

return {
    on_load = function() millennium.ready() end,
    on_unload = function() end,
    on_frontend_loaded = function() end,
}
