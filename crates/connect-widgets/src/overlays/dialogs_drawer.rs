use dioxus::prelude::*;

use crate::icons::{Icon, IconName};
use crate::input::{Button, ButtonVariant};

#[component]
pub fn ModalDialog(
    is_open: bool,
    on_close: EventHandler<MouseEvent>,
    #[props(default)] on_dismiss: Option<EventHandler<()>>,
    title: String,
    #[props(default)] description: Option<String>,
    #[props(default)] icon: Option<IconName>,
    #[props(default)] footer: Option<Element>,
    children: Element,
) -> Element {
    if !is_open {
        return rsx! {};
    }

    rsx! {
        div {
            class: "cw-modal-overlay",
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
                class: "cw-modal-scrim cw-anim-fade",
                onclick: move |evt| on_close.call(evt),
            }
            div {
                role: "dialog",
                aria_modal: "true",
                aria_label: "{title}",
                class: "cw-panel cw-anim-pop cw-stack-md",
                style: "position:relative;z-index:10;width:100%;max-width:440px;border-radius:24px;padding:22px 24px;",
                div {
                    class: "cw-row-between",
                    style: "align-items:flex-start;",
                    div {
                        class: "cw-row",
                        style: "align-items:flex-start;",
                        if let Some(ic) = icon {
                            div {
                                style: "width:40px;height:40px;border-radius:14px;background:var(--cw-bg-subtle);\
                                        border:1px solid var(--cw-border);display:flex;align-items:center;justify-content:center;flex-shrink:0;",
                                Icon { name: ic, size: 18, class: "cw-text-accent".to_string() }
                            }
                        }
                        div {
                            class: "cw-stack-xs",
                            h3 {
                                class: "cw-text-fg",
                                style: "font-size:17px;font-weight:800;margin:0;",
                                "{title}"
                            }
                            if let Some(desc) = description {
                                p { class: "cw-text-xs cw-text-muted", "{desc}" }
                            }
                        }
                    }
                    button {
                        r#type: "button",
                        aria_label: "Close dialog",
                        class: "cw-dock-btn",
                        style: "width:32px;height:32px;border-radius:999px;display:flex;align-items:center;justify-content:center;cursor:pointer;flex-shrink:0;",
                        onclick: move |evt| on_close.call(evt),
                        Icon { name: IconName::X, size: 15 }
                    }
                }
                div {
                    class: "cw-text-sm cw-text-fg",
                    {children}
                }
                if let Some(ft) = footer {
                    div {
                        class: "cw-row",
                        style: "justify-content:flex-end;gap:10px;padding-top:6px;",
                        {ft}
                    }
                }
            }
        }
    }
}

#[component]
pub fn ContentDialog(
    is_open: bool,
    on_close: EventHandler<MouseEvent>,
    #[props(default)] on_dismiss: Option<EventHandler<()>>,
    title: String,
    #[props(default)] description: Option<String>,
    #[props(default)] icon: Option<IconName>,
    #[props(default)] primary_button_text: Option<String>,
    #[props(default)] secondary_button_text: Option<String>,
    #[props(default = "Cancel".to_string())] close_button_text: String,
    #[props(default)] on_primary_click: Option<EventHandler<MouseEvent>>,
    #[props(default)] on_secondary_click: Option<EventHandler<MouseEvent>>,
    children: Element,
) -> Element {
    rsx! {
        ModalDialog {
            is_open: is_open,
            on_close: on_close,
            on_dismiss: on_dismiss,
            title: title,
            description: description,
            icon: icon,
            footer: Some(rsx! {
                Button {
                    variant: ButtonVariant::Standard,
                    onclick: move |evt| on_close.call(evt),
                    "{close_button_text}"
                }
                if let Some(sec_lbl) = secondary_button_text {
                    Button {
                        variant: ButtonVariant::Outline,
                        onclick: move |evt| {
                            if let Some(cb) = &on_secondary_click {
                                cb.call(evt);
                            }
                        },
                        "{sec_lbl}"
                    }
                }
                if let Some(pri_lbl) = primary_button_text {
                    Button {
                        variant: ButtonVariant::Accent,
                        onclick: move |evt| {
                            if let Some(cb) = &on_primary_click {
                                cb.call(evt);
                            }
                        },
                        "{pri_lbl}"
                    }
                }
            }),
            {children}
        }
    }
}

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
    if !is_open {
        return rsx! {};
    }

    let justify = if left_side { "justify-content:flex-start;" } else { "justify-content:flex-end;" };
    let anim_cls = if left_side { "cw-anim-slide-left" } else { "cw-anim-slide-right" };
    let dir_style = if left_side { "flex-direction:row;" } else { "flex-direction:row-reverse;" };
    let rail_border = if left_side {
        "border-right:1px solid var(--cw-border);"
    } else {
        "border-left:1px solid var(--cw-border);"
    };

    rsx! {
        div {
            class: "cw-drawer-overlay",
            style: "{justify}",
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
                style: "position:fixed;inset:0;background:rgba(0,0,0,0.34);backdrop-filter:blur(2px);",
                onclick: move |evt| on_close.call(evt),
            }
            div {
                role: "dialog",
                aria_label: "{title}",
                class: "cw-panel {anim_cls}",
                style: "position:relative;z-index:10;width:min(740px,100vw);height:100%;border-radius:0;display:flex;overflow:hidden;{dir_style}",
                div {
                    style: "width:208px;height:100%;background:var(--cw-bg-subtle);padding:16px;display:flex;flex-direction:column;flex-shrink:0;{rail_border}",
                    div {
                        class: "cw-row-between",
                        style: "margin-bottom:20px;",
                        span {
                            class: "cw-row cw-text-fg",
                            style: "font-size:15px;font-weight:800;",
                            span { style: "width:10px;height:10px;border-radius:999px;background:var(--cw-accent-primary);" }
                            span { "{title}" }
                        }
                        button {
                            r#type: "button",
                            aria_label: "Close drawer",
                            class: "cw-dock-btn",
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
                                        key: "{tab_id}",
                                        r#type: "button",
                                        role: "tab",
                                        aria_selected: "{active}",
                                        "data-active": "{active}",
                                        class: "cw-nav-item",
                                        onclick: move |_| on_tab_change.call(tab_id.clone()),
                                        span {
                                            class: "cw-row",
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
                    style: "flex:1 1 0%;min-width:0;overflow-y:auto;padding:24px 28px;",
                    {children}
                }
            }
        }
    }
}
