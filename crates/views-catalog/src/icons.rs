// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The icon names a view may use: the component library's icon set, without brand and product
//! marks. The names live in the text files under `icons/`, one per line in byte order, so no
//! file grows past the size limit. A host embeds the library's whole icon set to draw them.

use std::sync::OnceLock;

const PARTS: [&str; 3] = [
    include_str!("icons/a-c.txt"),
    include_str!("icons/d-o.txt"),
    include_str!("icons/p-z.txt"),
];

/// The names the authoring guide lists. Every other name in [`icons`] is accepted too.
pub const COMMON_ICONS: &[&str] = &[
    "add",
    "arrow-down",
    "arrow-left",
    "arrow-right",
    "arrow-up",
    "asterisk",
    "attachment",
    "ban",
    "battery",
    "battery-charging",
    "battery-full",
    "battery-low",
    "battery-medium",
    "battery-warning",
    "bell",
    "book-open",
    "bookmark",
    "bot",
    "building-2",
    "calendar",
    "camera",
    "case-sensitive",
    "chart-bar",
    "chart-line",
    "chart-pie",
    "chat",
    "check",
    "checkmark",
    "chevron-down",
    "chevron-left",
    "chevron-right",
    "chevron-up",
    "chevrons-up-down",
    "circle-alert",
    "circle-check",
    "circle-user",
    "circle-x",
    "close",
    "cloud",
    "code",
    "copy",
    "cpu",
    "currency-dollar",
    "cut",
    "dash",
    "dashboard",
    "delete",
    "document",
    "download",
    "edit",
    "education",
    "ellipsis",
    "ellipsis-vertical",
    "email",
    "error",
    "events",
    "external-link",
    "eye",
    "eye-off",
    "favorite",
    "file",
    "file-text",
    "filter",
    "flash",
    "folder",
    "folder-closed",
    "folder-open",
    "frame",
    "globe",
    "group",
    "hard-drive",
    "heart",
    "heart-off",
    "help",
    "home",
    "idea",
    "image",
    "inbox",
    "info",
    "information",
    "launch",
    "layout-dashboard",
    "link",
    "list",
    "loader",
    "loader-circle",
    "location",
    "locked",
    "login",
    "logout",
    "map",
    "maximize",
    "menu",
    "mic",
    "minimize",
    "minus",
    "moon",
    "network",
    "notification",
    "palette",
    "panel-bottom",
    "panel-left",
    "panel-right",
    "paste",
    "pause",
    "phone",
    "play",
    "plus",
    "printer",
    "purchase",
    "redo",
    "redo-2",
    "refresh-cw",
    "renew",
    "replace",
    "rocket",
    "rotate-cw",
    "save",
    "search",
    "send",
    "settings",
    "settings-2",
    "share",
    "shopping-cart",
    "sort-ascending",
    "sort-descending",
    "sparkles",
    "square",
    "square-terminal",
    "star",
    "star-fill",
    "star-off",
    "stop",
    "sun",
    "tag",
    "task",
    "thumbs-down",
    "thumbs-up",
    "time",
    "trash-can",
    "triangle-alert",
    "trophy",
    "undo",
    "undo-2",
    "unlocked",
    "upload",
    "user",
    "video",
    "view",
    "wallet",
    "warning",
];

/// Every icon name a view may use, in byte order.
pub fn icons() -> &'static [&'static str] {
    static ALL: OnceLock<Vec<&'static str>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut all: Vec<&str> = PARTS
            .iter()
            .flat_map(|p| p.lines())
            .filter(|l| !l.is_empty())
            .collect();
        all.sort_unstable();
        all.dedup();
        all
    })
}

/// Whether `name` is an icon a view may use.
pub fn is_icon(name: &str) -> bool {
    icons().binary_search(&name).is_ok()
}

/// The hint for a name that is not an icon: the names [`suggest_icons`] offers, or a pointer
/// to the icon list when it offers none.
pub fn icon_hint(name: &str) -> String {
    match suggest_icons(name).as_slice() {
        [] => "see the icon list".into(),
        [one] => format!("did you mean '{one}'?"),
        many => format!("did you mean one of: {}?", many.join(", ")),
    }
}

/// Up to four names to offer for a name that is not an icon: the closest spelling first, then
/// names that share one of its words (`trash-2` finds `trash-can`).
pub fn suggest_icons(name: &str) -> Vec<&'static str> {
    const MOST: usize = 4;
    let name = name.to_lowercase();
    let mut out: Vec<&'static str> = crate::closest(&name, icons().iter().copied())
        .into_iter()
        .collect();
    let words: Vec<&str> = name
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| w.len() >= 3)
        .collect();
    // Names that are one of the words, then names that start with one, then names that hold one.
    let ranks: [fn(&str, &str) -> bool; 3] = [
        |n, w| n == w,
        |n, w| n.split('-').next() == Some(w),
        |n, w| n.split('-').any(|part| part == w),
    ];
    for rank in ranks {
        for w in &words {
            for n in icons() {
                if out.len() == MOST {
                    return out;
                }
                if rank(n, w) && !out.contains(n) {
                    out.push(n);
                }
            }
        }
    }
    out
}
