pub(crate) const SECTIONS: [(&str, &str, &str); 4] = [
    (
        "general",
        "settings_section_general",
        "icons/sliders-horizontal.svg",
    ),
    (
        "workspace",
        "settings_section_workspace",
        "icons/app-window.svg",
    ),
    ("shortcuts", "settings_shortcuts", "icons/keyboard.svg"),
    ("developer", "settings_developer", "icons/code.svg"),
];

pub(super) fn section_index(section: &str) -> usize {
    let section = match section {
        "notifications" => "general",
        "storage" | "dev" => "developer",
        section => section,
    };
    SECTIONS
        .iter()
        .position(|(key, ..)| *key == section)
        .unwrap_or(0)
}
