return {
    { name = "steam-workspace", match = { class = "^steam_app_.*$" }, workspace = "3" },
    { name = "steam-immediate", match = { class = "^steam_app_.*$" }, immediate = true },
    { name = "steam-noblur", match = { class = "^steam_app_.*$" }, no_blur = true },
    -- Prevent the transparent Steam overlay window from stealing focus/input
    { name = "steam-overlay-input", match = { class = "^steamwebhelper$", title = "^$" }, no_initial_focus = true, allows_input = false },
}
