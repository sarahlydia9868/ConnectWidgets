use dioxus::prelude::*;

use super::focus_trap::use_presence;
use crate::icons::{Icon, IconName};
use crate::inputs::Kbd;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ShortcutBinding {
    pub keys: Vec<String>,
    pub description: String,
}

impl ShortcutBinding {
    pub fn new(keys: Vec<&str>, description: impl Into<String>) -> Self {
        Self {
            keys: keys.into_iter().map(ToString::to_string).collect(),
            description: description.into(),
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ShortcutGroup {
    pub title: String,
    pub icon: Option<IconName>,
    pub bindings: Vec<ShortcutBinding>,
}

impl ShortcutGroup {
    pub fn new(title: impl Into<String>, bindings: Vec<ShortcutBinding>) -> Self {
        Self {
            title: title.into(),
            icon: None,
            bindings,
        }
    }

    pub fn with_icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
}

/// Filters shortcut groups by substring match on group title, key labels, or descriptions.
pub fn filter_shortcut_groups(groups: &[ShortcutGroup], query: &str) -> Vec<ShortcutGroup> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return groups.to_vec();
    }
    groups
        .iter()
        .filter_map(|grp| {
            if grp.title.to_ascii_lowercase().contains(&q) {
                return Some(grp.clone());
            }
            let matched: Vec<ShortcutBinding> = grp
                .bindings
                .iter()
                .filter(|b| {
                    b.description.to_ascii_lowercase().contains(&q)
                        || b.keys.iter().any(|k| k.to_ascii_lowercase().contains(&q))
                })
                .cloned()
                .collect();
            if matched.is_empty() {
                None
            } else {
                Some(ShortcutGroup {
                    title: grp.title.clone(),
                    icon: grp.icon,
                    bindings: matched,
                })
            }
        })
        .collect()
}

#[component]
pub fn ShortcutSheetModal(
    is_open: bool,
    on_close: EventHandler<()>,
    #[props(default = "Keyboard Shortcuts".to_string())] title: String,
    groups: Vec<ShortcutGroup>,
) -> Element {
    let mut query = use_signal(String::new);
    let (mounted, closing) = use_presence(is_open, 170);

    if !mounted {
        return rsx! {};
    }

    let q = query();
    let visible_groups = filter_shortcut_groups(&groups, &q);
    let scrim_cls = if closing { "cw-modal-scrim cw-scrim-out" } else { "cw-modal-scrim cw-anim-fade" };
    let win_cls = if closing {
        "cw-window cw-shortcut-modal cw-window-pop-out"
    } else {
        "cw-window cw-shortcut-modal cw-anim-pop"
    };

    rsx! {
        div {
            "data-closing": "{closing}",
            class: "cw-modal-overlay",
            style: if closing { "pointer-events:none;" } else { "" },
            onkeydown: move |evt| {
                if matches!(evt.key(), Key::Escape) {
                    evt.prevent_default();
                    on_close.call(());
                }
            },
            div {
                class: "{scrim_cls}",
                onclick: move |_| on_close.call(()),
            }
            div {
                role: "dialog",
                aria_modal: "true",
                aria_label: "{title}",
                class: "{win_cls}",
                onclick: move |evt| evt.stop_propagation(),

                div {
                    class: "cw-row-between",
                    style: "padding:14px 18px;border-bottom:1px solid var(--cw-border);",
                    div {
                        class: "cw-row",
                        style: "gap:10px;",
                        Icon { name: IconName::Terminal, size: 17, class: "cw-text-accent".to_string() }
                        span { class: "cw-text-fg", style: "font-size:15px;font-weight:800;", "{title}" }
                    }
                    button {
                        r#type: "button",
                        aria_label: "Close keyboard shortcuts",
                        class: "cw-btn-subtle",
                        style: "width:28px;height:28px;border-radius:999px;display:flex;align-items:center;justify-content:center;cursor:pointer;",
                        onclick: move |_| on_close.call(()),
                        Icon { name: IconName::X, size: 14 }
                    }
                }

                div {
                    style: "padding:12px 18px;border-bottom:1px solid var(--cw-border);",
                    div {
                        class: "cw-input-wrap cw-input-surface",
                        Icon { name: IconName::Search, size: 15, class: "cw-text-muted".to_string() }
                        input {
                            r#type: "text",
                            placeholder: "Filter shortcuts by action or key (e.g. Shift, Snap, Zoom)...",
                            aria_label: "Filter keyboard shortcuts",
                            value: "{q}",
                            class: "cw-input-bare",
                            oninput: move |evt| query.set(evt.value()),
                        }
                    }
                }

                div {
                    class: "cw-shortcut-grid",
                    if visible_groups.is_empty() {
                        div {
                            class: "cw-text-xs cw-text-muted",
                            style: "grid-column:1 / -1;padding:24px;text-align:center;",
                            "No shortcuts match \"{q}\"."
                        }
                    } else {
                        for grp in visible_groups.iter() {
                            div {
                                key: "{grp.title}",
                                class: "cw-shortcut-group",
                                div {
                                    class: "cw-row",
                                    style: "gap:6px;margin-bottom:6px;",
                                    if let Some(ic) = grp.icon {
                                        Icon { name: ic, size: 13, class: "cw-text-accent".to_string() }
                                    }
                                    span { class: "cw-label-caps", "{grp.title}" }
                                }
                                for (b_idx, bind) in grp.bindings.iter().enumerate() {
                                    div {
                                        key: "{grp.title}-{b_idx}",
                                        class: "cw-shortcut-row",
                                        span { class: "cw-text-xs cw-text-fg", "{bind.description}" }
                                        span {
                                            class: "cw-row",
                                            style: "gap:4px;flex-shrink:0;",
                                            for (k_idx, k) in bind.keys.iter().enumerate() {
                                                Kbd { key: "{k_idx}-{k}", "{k}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
