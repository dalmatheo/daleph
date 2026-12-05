-- Hyprland Lua greeter configuration (`/etc/daleph/hyprland-greeter.lua`).
-- Automatically reads the system/TTY keymap from `/etc/vconsole.conf`.

local function read_vconsole_layout()
    local f = io.open("/etc/vconsole.conf", "r")
    if not f then
        return "us"
    end
    local xkb, keymap
    for line in f:lines() do
        local k, v = line:match("^%s*([%w_]+)%s*=%s*(.+)%s*$")
        if k and v then
            v = v:gsub('^["\']', ""):gsub('["\']$', "")
            if k == "XKBLAYOUT" and v ~= "" then
                xkb = v
            elseif k == "KEYMAP" and v ~= "" then
                keymap = v
            end
        end
    end
    f:close()
    if xkb then
        return xkb
    end
    local map = {
        ["fr"] = "fr",
        ["fr-pc"] = "fr",
        ["fr-latin9"] = "fr",
        ["fr-bepo"] = "fr",
        ["uk"] = "gb",
        ["de-latin1"] = "de",
        ["jp106"] = "jp",
    }
    if keymap then
        return map[keymap] or keymap:match("^([a-zA-Z]+)") or "us"
    end
    return "us"
end

hl.on("hyprland.start", function()
    hl.exec_cmd("daleph-greeter")
end)

hl.monitor({
    output = "",
    mode = "preferred",
    position = "auto",
    scale = 1,
})

hl.config({
    misc = {
        disable_hyprland_logo = true,
        disable_splash_rendering = true,
    },
    input = {
        kb_layout = read_vconsole_layout(),
        kb_options = "grp:alt_shift_toggle",
    },
})
