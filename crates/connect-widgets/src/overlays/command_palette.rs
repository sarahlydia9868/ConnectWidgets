use dioxus::prelude::*;

use super::flyouts::FlyoutMenuItem;
use crate::icons::{Icon, IconName};
use crate::inputs::Kbd;
use crate::theme::use_connect_theme;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct CommandPaletteItem {
    pub id: String,
    pub label: String,
    pub group: Option<String>,
    pub subtitle: Option<String>,
    pub icon: Option<IconName>,
    pub shortcut: Option<String>,
    pub keywords: Vec<String>,
    pub disabled: bool,
}

impl CommandPaletteItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            group: None,
            subtitle: None,
            icon: None,
            shortcut: None,
            keywords: Vec::new(),
            disabled: false,
        }
    }

    pub fn with_group(mut self, group: impl Into<String>) -> Self {
        self.group = Some(group.into());
        self
    }

    pub fn with_subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn with_icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn with_shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    pub fn with_keywords(mut self, keywords: Vec<String>) -> Self {
        self.keywords = keywords;
        self
    }
}

pub fn filter_palette_items(items: &[CommandPaletteItem], query: &str) -> Vec<CommandPaletteItem> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return items.to_vec();
    }
    items
        .iter()
        .filter(|item| {
            item.label.to_ascii_lowercase().contains(&q)
                || item
                    .group
                    .as_ref()
                    .is_some_and(|g| g.to_ascii_lowercase().contains(&q))
                || item
                    .subtitle
                    .as_ref()
                    .is_some_and(|s| s.to_ascii_lowercase().contains(&q))
                || item
                    .keywords
                    .iter()
                    .any(|kw| kw.to_ascii_lowercase().contains(&q))
        })
        .cloned()
        .collect()
}

pub fn clamp_context_menu_coords(
    click_x: f64,
    click_y: f64,
    viewport: (f64, f64),
    menu_width: f64,
    menu_height: f64,
) -> (f64, f64) {
    let margin = 12.0;
    let max_x = (viewport.0 - menu_width - margin).max(margin);
    let max_y = (viewport.1 - menu_height - margin).max(margin);
    (click_x.clamp(margin, max_x), click_y.clamp(margin, max_y))
}

#[component]
pub fn CommandPalette(
    is_open: bool,
    on_close: EventHandler<()>,
    items: Vec<CommandPaletteItem>,
    on_select: EventHandler<String>,
    #[props(default = "Type a command or search...".to_string())] placeholder: String,
    #[props(default = "No matching commands".to_string())] empty_label: String,
) -> Element {
    let mut query = use_signal(String::new);
    let mut highlight_idx = use_signal(|| 0_usize);

    use_effect(use_reactive!(|(is_open,)| {
        if is_open {
            query.set(String::new());
            highlight_idx.set(0);
        }
    }));

    if !is_open {
        return rsx! {};
    }

    let filtered = filter_palette_items(&items, &query());
    let active_hi = if filtered.is_empty() {
        0
    } else {
        highlight_idx().min(filtered.len() - 1)
    };
    let key_items = filtered.clone();

    rsx! {
        div {
            class: "cw-modal-overlay",
            style: "align-items:flex-start;padding-top:11vh;z-index:9400;",
            div {
                aria_hidden: "true",
                class: "cw-modal-scrim cw-anim-fade",
                onclick: move |_| on_close.call(()),
            }
            div {
                role: "dialog",
                aria_modal: "true",
                aria_label: "Command palette",
                class: "cw-flyout cw-anim-pop",
                style: "position:relative;z-index:10;width:100%;max-width:540px;border-radius:22px;overflow:hidden;",
                onkeydown: move |evt| {
                    match evt.key() {
                        Key::Escape => {
                            evt.prevent_default();
                            on_close.call(());
                        }
                        Key::ArrowDown => {
                            if !key_items.is_empty() {
                                evt.prevent_default();
                                highlight_idx.set((active_hi + 1) % key_items.len());
                            }
                        }
                        Key::ArrowUp => {
                            if !key_items.is_empty() {
                                evt.prevent_default();
                                let prev = if active_hi == 0 {
                                    key_items.len() - 1
                                } else {
                                    active_hi - 1
                                };
                                highlight_idx.set(prev);
                            }
                        }
                        Key::Enter => {
                            if let Some(chosen) = key_items.get(active_hi) {
                                if !chosen.disabled {
                                    evt.prevent_default();
                                    let chosen_id = chosen.id.clone();
                                    on_close.call(());
                                    on_select.call(chosen_id);
                                }
                            }
                        }
                        _ => {}
                    }
                },
                div {
                    class: "cw-row",
                    style: "padding:14px 16px;border-bottom:1px solid var(--cw-border);gap:10px;",
                    Icon { name: IconName::Search, size: 16, class: "cw-text-accent".to_string() }
                    input {
                        r#type: "text",
                        autofocus: true,
                        value: "{query}",
                        placeholder: "{placeholder}",
                        aria_label: "Search commands",
                        class: "cw-input-bare",
                        style: "font-size:14.5px;",
                        oninput: move |evt| {
                            query.set(evt.value());
                            highlight_idx.set(0);
                        },
                    }
                    button {
                        r#type: "button",
                        aria_label: "Close command palette",
                        style: "cursor:pointer;display:inline-flex;",
                        onclick: move |_| on_close.call(()),
                        Kbd { "Esc" }
                    }
                }

                div {
                    role: "listbox",
                    style: "max-height:340px;overflow-y:auto;padding:8px;display:flex;flex-direction:column;gap:3px;",
                    if filtered.is_empty() {
                        div {
                            class: "cw-text-xs cw-text-subtle",
                            style: "padding:26px 14px;text-align:center;",
                            "{empty_label}"
                        }
                    } else {
                        for (idx, item) in filtered.iter().enumerate() {
                            {
                                let show_group = match (idx, &item.group) {
                                    (0, Some(_)) => true,
                                    (i, Some(g)) => filtered.get(i - 1).and_then(|p| p.group.as_ref()) != Some(g),
                                    _ => false,
                                };
                                let group_lbl = item.group.clone().unwrap_or_default();
                                let item_id = item.id.clone();
                                let item_lbl = item.label.clone();
                                let item_sub = item.subtitle.clone();
                                let item_icon = item.icon;
                                let item_sc = item.shortcut.clone();
                                let disabled = item.disabled;
                                let highlighted = idx == active_hi;
                                rsx! {
                                    div {
                                        key: "{item_id}",
                                        if show_group {
                                            div {
                                                class: "cw-label-caps",
                                                style: "padding:8px 10px 4px;",
                                                "{group_lbl}"
                                            }
                                        }
                                        button {
                                            r#type: "button",
                                            role: "option",
                                            disabled: disabled,
                                            aria_selected: "{highlighted}",
                                            "data-highlighted": "{highlighted}",
                                            class: "cw-menu-item",
                                            onmouseenter: move |_| highlight_idx.set(idx),
                                            onclick: move |_| {
                                                if !disabled {
                                                    on_close.call(());
                                                    on_select.call(item_id.clone());
                                                }
                                            },
                                            span {
                                                class: "cw-row cw-flex-1",
                                                if let Some(ic) = item_icon {
                                                    Icon { name: ic, size: 15, class: "cw-text-accent".to_string() }
                                                }
                                                span {
                                                    class: "cw-stack-xs cw-flex-1",
                                                    span { class: "cw-truncate", style: "font-weight:600;", "{item_lbl}" }
                                                    if let Some(sub) = item_sub {
                                                        span { class: "cw-text-xs cw-text-muted cw-truncate", "{sub}" }
                                                    }
                                                }
                                            }
                                            if let Some(sc) = item_sc {
                                                Kbd { "{sc}" }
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

#[component]
pub fn ContextMenuArea(
    items: Vec<FlyoutMenuItem>,
    on_select: EventHandler<String>,
    #[props(default = 205.0)] min_width: f64,
    #[props(default)] class: String,
    #[props(default)] style: String,
    children: Element,
) -> Element {
    let theme = use_connect_theme();
    let mut open_pos: Signal<Option<(f64, f64)>> = use_signal(|| None);
    let est_h = (items.len() as f64 * 38.0 + 16.0).clamp(80.0, 340.0);
    let current_pos = open_pos();

    rsx! {
        div {
            class: if current_pos.is_some() { "cw-flyout-open {class}" } else { "{class}" },
            style: "{style}",
            oncontextmenu: move |evt| {
                evt.prevent_default();
                let coords = evt.data().client_coordinates();
                let raw_x = coords.x;
                let raw_y = coords.y;
                spawn(async move {
                    let vp = theme.viewport_size().await;
                    let clamped = clamp_context_menu_coords(raw_x, raw_y, vp, min_width, est_h);
                    open_pos.set(Some(clamped));
                });
            },
            onkeydown: move |evt| {
                if current_pos.is_some() && evt.key() == Key::Escape {
                    evt.prevent_default();
                    open_pos.set(None);
                }
            },
            {children}

            if let Some((lx, ly)) = current_pos {
                div {
                    class: "cw-backdrop-dismiss",
                    style: "z-index:9100;",
                    onclick: move |_| open_pos.set(None),
                    oncontextmenu: move |evt| {
                        evt.prevent_default();
                        open_pos.set(None);
                    },
                }
                div {
                    role: "menu",
                    class: "cw-flyout cw-anim-flyout",
                    style: "position:fixed;left:{lx:.1}px;top:{ly:.1}px;min-width:{min_width:.1}px;z-index:9200;\
                            border-radius:16px;padding:6px;display:flex;flex-direction:column;gap:3px;",
                    for item in items.iter() {
                        {
                            let id = item.id.clone();
                            let lbl = item.label.clone();
                            let ic = item.icon;
                            let sc = item.shortcut.clone();
                            let danger = item.danger;
                            let div_before = item.divider_before;
                            let disabled = item.disabled;
                            rsx! {
                                div {
                                    key: "{id}",
                                    if div_before {
                                        div { style: "height:1px;background:var(--cw-border);margin:4px 0;" }
                                    }
                                    button {
                                        r#type: "button",
                                        role: "menuitem",
                                        disabled: disabled,
                                        "data-danger": "{danger}",
                                        class: "cw-menu-item",
                                        onclick: move |evt| {
                                            evt.stop_propagation();
                                            if !disabled {
                                                open_pos.set(None);
                                                on_select.call(id.clone());
                                            }
                                        },
                                        span {
                                            class: "cw-row",
                                            if let Some(icon_name) = ic {
                                                Icon { name: icon_name, size: 14 }
                                            }
                                            span { "{lbl}" }
                                        }
                                        if let Some(shortcut) = sc {
                                            span { class: "cw-mono cw-text-xs cw-text-subtle", "{shortcut}" }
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
