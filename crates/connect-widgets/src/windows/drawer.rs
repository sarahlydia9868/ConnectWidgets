use dioxus::prelude::*;

use crate::icons::{Icon, IconName};
use crate::overlays::{use_dialog_focus_trap, use_presence};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct DrawerTab {
    pub id: String,
    pub label: String,
    pub icon: Option<IconName>,
}

impl DrawerTab {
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
pub fn DrawerShell(
    is_open: bool,
    on_close: EventHandler<MouseEvent>,
    #[props(default)] on_dismiss: Option<EventHandler<()>>,
    #[props(default = "Preferences".to_string())] title: String,
    tabs: Vec<DrawerTab>,
    active_tab: String,
    on_tab_change: EventHandler<String>,
    #[props(default = false)] left_side: bool,
    #[props(default)] footer: Option<Element>,
    children: Element,
) -> Element {
    let trap_id = use_dialog_focus_trap(is_open);
    let mut prev_tab = use_signal(|| active_tab.clone());
    let mut nav_dir = use_signal(|| "down");
    if *prev_tab.peek() != active_tab {
        let prev = prev_tab.peek().clone();
        let old_i = tabs.iter().position(|t| t.id == prev).unwrap_or(0);
        let new_i = tabs.iter().position(|t| t.id == active_tab).unwrap_or(0);
        nav_dir.set(if new_i < old_i { "up" } else { "down" });
        prev_tab.set(active_tab.clone());
    }
    let cur_dir = *nav_dir.peek();
    let (mounted, closing) = use_presence(is_open, 185);
    if !mounted {
        return rsx! {};
    }

    let justify = if left_side { "justify-content:flex-start;" } else { "justify-content:flex-end;" };
    let anim_cls = if closing {
        if left_side { "cw-drawer-out-left" } else { "cw-drawer-out-right" }
    } else if left_side {
        "cw-anim-slide-left"
    } else {
        "cw-anim-slide-right"
    };
    let scrim_cls = if closing { "cw-drawer-scrim cw-scrim-out" } else { "cw-drawer-scrim cw-anim-fade" };
    let ptr_guard = if closing { "pointer-events:none;" } else { "" };
    let dir_style = if left_side { "flex-direction:row;" } else { "flex-direction:row-reverse;" };
    let rail_border = if left_side {
        "border-right:1px solid var(--cw-border);"
    } else {
        "border-left:1px solid var(--cw-border);"
    };

    rsx! {
        div {
            "data-cw-trap-id": "{trap_id}",
            "data-cw-focus-trap": "true",
            "data-closing": "{closing}",
            class: "cw-drawer-overlay",
            style: "{justify}{ptr_guard}",
            tabindex: "-1",
            onkeydown: move |evt| {
                if evt.key() == Key::Escape {
                    if let Some(dismiss) = &on_dismiss {
                        evt.prevent_default();
                        dismiss.call(());
                    }
                }
            },
            div {
                aria_hidden: "true",
                class: "{scrim_cls}",
                onclick: move |evt| on_close.call(evt),
            }
            div {
                role: "dialog",
                aria_label: "{title}",
                class: "cw-window {anim_cls}",
                style: "position:relative;z-index:10;width:min(740px,100vw);height:100%;border-radius:0;display:flex;overflow:hidden;{dir_style}",
                div {
                    style: "width:clamp(156px,42vw,208px);height:100%;background:var(--cw-bg-subtle);\
                            padding:calc(16px + var(--cw-safe-top, 0px)) 14px calc(16px + var(--cw-safe-bottom, 0px));\
                            display:flex;flex-direction:column;flex-shrink:0;{rail_border}",
                    div {
                        class: "cw-row-between",
                        style: "margin-bottom:18px;gap:6px;flex-wrap:nowrap;",
                        span {
                            class: "cw-row cw-text-fg cw-truncate",
                            style: "font-size:15px;font-weight:800;min-width:0;",
                            span { style: "width:10px;height:10px;border-radius:999px;background:var(--cw-accent-primary);flex-shrink:0;" }
                            span { class: "cw-truncate", "{title}" }
                        }
                        button {
                            r#type: "button",
                            aria_label: "Close drawer",
                            class: "cw-dock-btn cw-shrink-0",
                            style: "width:32px;height:32px;border-radius:999px;display:flex;align-items:center;justify-content:center;cursor:pointer;",
                            onclick: move |evt| on_close.call(evt),
                            Icon { name: IconName::X, size: 15 }
                        }
                    }

                    nav {
                        role: "tablist",
                        style: "flex:1 1 0%;overflow-y:auto;display:flex;flex-direction:column;gap:6px;",
                        for tab in tabs.iter() {
                            {
                                let active = tab.id == active_tab;
                                let tab_id = tab.id.clone();
                                let tab_lbl = tab.label.clone();
                                let tab_icon = tab.icon;
                                let icon_cls = if active { "cw-text-accent" } else { "cw-text-muted" };
                                rsx! {
                                    button {
                                        key: "{tab.id}",
                                        r#type: "button",
                                        role: "tab",
                                        aria_selected: "{active}",
                                        "data-active": "{active}",
                                        class: "cw-nav-item",
                                        onclick: move |_| on_tab_change.call(tab_id.clone()),
                                        if active {
                                            span { class: "cw-nav-pill" }
                                        }
                                        span {
                                            class: "cw-row",
                                            style: if active { "padding-left:4px;" } else { "" },
                                            if let Some(ic) = tab_icon {
                                                Icon { name: ic, size: 15, class: icon_cls.to_string() }
                                            }
                                            span { "{tab_lbl}" }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    if let Some(ft) = footer {
                        div { style: "padding-top:12px;", {ft} }
                    }
                }

                div {
                    style: "flex:1 1 0%;min-width:0;overflow-y:auto;\
                            padding:calc(20px + var(--cw-safe-top, 0px)) clamp(14px, 3.5vw, 28px) calc(20px + var(--cw-safe-bottom, 0px));",
                    div {
                        key: "{active_tab}",
                        "data-nav-dir": "{cur_dir}",
                        class: "cw-view-stage cw-w-full",
                        {children}
                    }
                }
            }
        }
    }
}
