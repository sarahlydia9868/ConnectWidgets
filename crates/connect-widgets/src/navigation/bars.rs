use std::rc::Rc;

use dioxus::prelude::*;

use crate::icons::{Icon, IconName};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct BreadcrumbEntry {
    pub id: String,
    pub label: String,
    pub clickable: bool,
}

impl BreadcrumbEntry {
    pub fn new(id: impl Into<String>, label: impl Into<String>, clickable: bool) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            clickable,
        }
    }
}

#[component]
pub fn BreadcrumbBar(
    items: Vec<BreadcrumbEntry>,
    #[props(default)] on_navigate: Option<EventHandler<String>>,
) -> Element {
    let last_idx = items.len().saturating_sub(1);

    rsx! {
        nav {
            aria_label: "Breadcrumb",
            ol {
                class: "cw-row-wrap cw-text-sm",
                style: "list-style:none;margin:0;padding:0;gap:6px;",
                for (idx, item) in items.iter().enumerate() {
                    {
                        let is_last = idx == last_idx;
                        let item_id = item.id.clone();
                        let item_lbl = item.label.clone();
                        let can_click = item.clickable && !is_last && on_navigate.is_some();
                        rsx! {
                            li {
                                key: "{item_id}",
                                class: "cw-row",
                                style: "gap:6px;",
                                if can_click {
                                    button {
                                        r#type: "button",
                                        class: "cw-text-muted",
                                        style: "font-weight:500;cursor:pointer;",
                                        onclick: move |_| {
                                            if let Some(nav) = &on_navigate {
                                                nav.call(item_id.clone());
                                            }
                                        },
                                        "{item_lbl}"
                                    }
                                } else {
                                    span {
                                        class: if is_last { "cw-text-fg" } else { "cw-text-muted" },
                                        style: if is_last { "font-weight:700;" } else { "" },
                                        "{item_lbl}"
                                    }
                                }
                                if !is_last {
                                    Icon { name: IconName::ChevronRight, size: 14, class: "cw-text-subtle".to_string() }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct CommandAction {
    pub id: String,
    pub label: String,
    pub icon: Option<IconName>,
    pub active: bool,
    pub disabled: bool,
}

impl CommandAction {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            active: false,
            disabled: false,
        }
    }

    pub fn with_icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
}

#[component]
pub fn CommandBar(
    primary_commands: Vec<CommandAction>,
    #[props(default)] secondary_commands: Vec<CommandAction>,
    on_command: EventHandler<String>,
) -> Element {
    let mut overflow_open = use_signal(|| false);
    let mut flip_up = use_signal(|| false);
    let mut anchor_data: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let is_open = overflow_open();
    let flip_attr = if flip_up() { "top" } else { "bottom" };

    rsx! {
        div {
            role: "toolbar",
            class: "cw-pill-bar cw-row-wrap",
            style: "border-radius:16px;padding:6px 8px;display:inline-flex;gap:4px;",
            for cmd in primary_commands.iter() {
                {
                    let cmd_id = cmd.id.clone();
                    let cmd_lbl = cmd.label.clone();
                    let cmd_icon = cmd.icon;
                    let cmd_disabled = cmd.disabled;
                    let cls = if cmd.active {
                        "cw-btn cw-btn-sm cw-btn-accent"
                    } else {
                        "cw-btn cw-btn-sm cw-btn-subtle"
                    };
                    rsx! {
                        button {
                            key: "{cmd_id}",
                            r#type: "button",
                            disabled: cmd_disabled,
                            class: "{cls}",
                            onclick: move |_| on_command.call(cmd_id.clone()),
                            if let Some(ic) = cmd_icon {
                                Icon { name: ic, size: 14 }
                            }
                            span { "{cmd_lbl}" }
                        }
                    }
                }
            }

            if !secondary_commands.is_empty() {
                span { style: "width:1px;height:20px;background:var(--cw-border);margin:0 4px;" }
                div {
                    class: if is_open { "cw-anchor-wrap cw-flyout-open" } else { "cw-anchor-wrap" },
                    onmounted: move |evt| anchor_data.set(Some(evt.data())),
                    button {
                        r#type: "button",
                        aria_label: "More commands",
                        aria_expanded: "{is_open}",
                        class: "cw-btn-subtle",
                        style: "width:32px;height:32px;border-radius:10px;display:flex;align-items:center;justify-content:center;cursor:pointer;",
                        onclick: move |_| {
                            let next = !overflow_open();
                            overflow_open.set(next);
                            if next {
                                spawn(async move {
                                    if let Some(el) = anchor_data() {
                                        if let Ok(rect) = el.get_client_rect().await {
                                            flip_up.set(rect.origin.y > 460.0);
                                        }
                                    }
                                });
                            }
                        },
                        Icon { name: IconName::MoreHorizontal, size: 16 }
                    }

                    if is_open {
                        div { class: "cw-backdrop-dismiss", onclick: move |_| overflow_open.set(false) }
                        div {
                            role: "menu",
                            "data-align": "end",
                            "data-flip": "{flip_attr}",
                            class: "cw-flyout cw-anim-flyout cw-dropdown-panel",
                            for cmd in secondary_commands.iter() {
                                {
                                    let cmd_id = cmd.id.clone();
                                    let cmd_lbl = cmd.label.clone();
                                    let cmd_icon = cmd.icon;
                                    rsx! {
                                        button {
                                            key: "{cmd_id}",
                                            r#type: "button",
                                            role: "menuitem",
                                            class: "cw-menu-item",
                                            onclick: move |_| {
                                                overflow_open.set(false);
                                                on_command.call(cmd_id.clone());
                                            },
                                            span {
                                                class: "cw-row",
                                                if let Some(ic) = cmd_icon {
                                                    Icon { name: ic, size: 14, class: "cw-text-muted".to_string() }
                                                }
                                                span { "{cmd_lbl}" }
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
pub fn Pagination(
    page: u32,
    total_pages: u32,
    on_page_change: EventHandler<u32>,
) -> Element {
    let safe_total = total_pages.max(1);
    let pages: Vec<u32> = (1..=safe_total)
        .filter(|p| *p == 1 || *p == safe_total || p.abs_diff(page) <= 1)
        .collect();

    rsx! {
        nav {
            aria_label: "Pagination",
            class: "cw-row",
            style: "gap: 6px;",
            button {
                r#type: "button",
                aria_label: "Previous page",
                disabled: page <= 1,
                class: "cw-icon-btn cw-icon-btn-sm cw-btn-standard",
                onclick: move |_| on_page_change.call(page.saturating_sub(1).max(1)),
                Icon { name: IconName::ChevronLeft, size: 15 }
            }
            for (idx, p) in pages.iter().enumerate() {
                {
                    let pg = *p;
                    let show_gap = idx > 0 && pg > pages[idx - 1] + 1;
                    let active = pg == page;
                    let cls = if active {
                        "cw-icon-btn cw-icon-btn-sm cw-btn-accent cw-tabular cw-text-xs"
                    } else {
                        "cw-icon-btn cw-icon-btn-sm cw-btn-standard cw-tabular cw-text-xs"
                    };
                    rsx! {
                        span {
                            key: "{pg}",
                            class: "cw-row",
                            style: "gap: 6px;",
                            if show_gap {
                                span { class: "cw-text-xs cw-text-subtle", "…" }
                            }
                            button {
                                r#type: "button",
                                class: "{cls}",
                                style: "font-weight:700;",
                                onclick: move |_| on_page_change.call(pg),
                                "{pg}"
                            }
                        }
                    }
                }
            }
            button {
                r#type: "button",
                aria_label: "Next page",
                disabled: page >= safe_total,
                class: "cw-icon-btn cw-icon-btn-sm cw-btn-standard",
                onclick: move |_| on_page_change.call((page + 1).min(safe_total)),
                Icon { name: IconName::ChevronRight, size: 15 }
            }
        }
    }
}
