use dioxus::prelude::*;

use crate::icons::{Icon, IconName};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TabOption {
    pub id: String,
    pub label: String,
    pub icon: Option<IconName>,
}

impl TabOption {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
        }
    }

    pub fn with_icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
}

#[component]
pub fn SegmentedControl(
    options: Vec<TabOption>,
    value: String,
    on_change: EventHandler<String>,
) -> Element {
    rsx! {
        div {
            role: "tablist",
            class: "cw-pill-bar",
            style: "display:inline-flex;align-items:center;padding:4px;border-radius:14px;gap:4px;",
            for opt in options.iter() {
                {
                    let active = opt.id == value;
                    let opt_id = opt.id.clone();
                    let opt_lbl = opt.label.clone();
                    let opt_icon = opt.icon;
                    let item_cls = if active {
                        "cw-pill-indicator cw-row cw-text-xs"
                    } else {
                        "cw-btn-subtle cw-row cw-text-xs cw-text-muted"
                    };
                    rsx! {
                        button {
                            key: "{opt_id}",
                            r#type: "button",
                            role: "tab",
                            aria_selected: "{active}",
                            class: "{item_cls}",
                            style: "height:30px;padding:0 14px;border-radius:10px;font-weight:600;cursor:pointer;gap:6px;",
                            onclick: move |_| on_change.call(opt_id.clone()),
                            if let Some(ic) = opt_icon {
                                Icon { name: ic, size: 14 }
                            }
                            span { "{opt_lbl}" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn PivotTabs(
    tabs: Vec<TabOption>,
    active_tab: String,
    on_change: EventHandler<String>,
) -> Element {
    rsx! {
        div {
            role: "tablist",
            class: "cw-row-wrap",
            style: "gap:22px;border-bottom:1px solid var(--cw-border);",
            for tab in tabs.iter() {
                {
                    let active = tab.id == active_tab;
                    let tab_id = tab.id.clone();
                    let tab_lbl = tab.label.clone();
                    let tab_icon = tab.icon;
                    let text_cls = if active { "cw-row cw-text-sm cw-text-fg" } else { "cw-row cw-text-sm cw-text-muted" };
                    rsx! {
                        button {
                            key: "{tab_id}",
                            r#type: "button",
                            role: "tab",
                            aria_selected: "{active}",
                            class: "{text_cls}",
                            style: "position:relative;padding:8px 2px 11px;font-weight:700;cursor:pointer;gap:6px;",
                            onclick: move |_| on_change.call(tab_id.clone()),
                            if let Some(ic) = tab_icon {
                                Icon { name: ic, size: 15 }
                            }
                            span { "{tab_lbl}" }
                            if active {
                                span {
                                    style: "position:absolute;left:0;right:0;bottom:-1px;height:2.5px;border-radius:999px;background:var(--cw-accent-primary);",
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
pub struct TabViewItem {
    pub id: String,
    pub title: String,
    pub icon: Option<IconName>,
}

impl TabViewItem {
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            icon: None,
        }
    }

    pub fn with_icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
}

#[component]
pub fn TabView(
    tabs: Vec<TabViewItem>,
    active_tab_id: String,
    on_select_tab: EventHandler<String>,
    #[props(default)] on_close_tab: Option<EventHandler<String>>,
    #[props(default)] on_add_tab: Option<EventHandler<MouseEvent>>,
    children: Element,
) -> Element {
    rsx! {
        div {
            class: "cw-card cw-w-full",
            style: "border-radius:18px;overflow:hidden;",
            div {
                role: "tablist",
                class: "cw-no-scrollbar",
                style: "display:flex;align-items:center;gap:4px;padding:6px 8px 0;background:var(--cw-bg-subtle);border-bottom:1px solid var(--cw-border);overflow-x:auto;",
                for tab in tabs.iter() {
                    {
                        let active = tab.id == active_tab_id;
                        let tab_id = tab.id.clone();
                        let close_id = tab.id.clone();
                        let tab_title = tab.title.clone();
                        let tab_icon = tab.icon;
                        let tab_style = if active {
                            "display:inline-flex;align-items:center;gap:8px;height:34px;padding:0 12px;border-top-left-radius:10px;border-top-right-radius:10px;\
                             background:var(--cw-bg-card-hover);border:1px solid var(--cw-border);border-bottom:0;font-weight:600;cursor:pointer;"
                        } else {
                            "display:inline-flex;align-items:center;gap:8px;height:34px;padding:0 12px;border-top-left-radius:10px;border-top-right-radius:10px;\
                             color:var(--cw-text-secondary);cursor:pointer;"
                        };
                        rsx! {
                            div {
                                key: "{tab_id}",
                                style: "{tab_style}",
                                onclick: move |_| on_select_tab.call(tab_id.clone()),
                                if let Some(ic) = tab_icon {
                                    Icon { name: ic, size: 14, class: "cw-text-accent".to_string() }
                                }
                                span { class: "cw-text-xs", "{tab_title}" }
                                if let Some(close_fn) = &on_close_tab {
                                    {
                                        let close_handler = *close_fn;
                                        rsx! {
                                            button {
                                                r#type: "button",
                                                aria_label: "Close {tab_title}",
                                                class: "cw-text-subtle",
                                                style: "display:flex;padding:2px;border-radius:6px;cursor:pointer;",
                                                onclick: move |evt| {
                                                    evt.stop_propagation();
                                                    close_handler.call(close_id.clone());
                                                },
                                                Icon { name: IconName::X, size: 12 }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                if let Some(add_fn) = &on_add_tab {
                    {
                        let add_handler = *add_fn;
                        rsx! {
                            button {
                                r#type: "button",
                                aria_label: "Add tab",
                                class: "cw-btn-subtle",
                                style: "width:28px;height:28px;border-radius:8px;display:flex;align-items:center;justify-content:center;cursor:pointer;margin-bottom:3px;",
                                onclick: move |evt| add_handler.call(evt),
                                Icon { name: IconName::Plus, size: 14 }
                            }
                        }
                    }
                }
            }
            div {
                style: "padding:16px 18px;",
                {children}
            }
        }
    }
}
