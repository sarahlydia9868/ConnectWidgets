use dioxus::prelude::*;

use super::focus_trap::{use_dialog_focus_trap, use_presence};
use crate::icons::{Icon, IconName};
use crate::inputs::{Button, ButtonVariant};

#[component]
pub fn ModalDialog(
    is_open: bool,
    on_close: EventHandler<MouseEvent>,
    #[props(default)] on_dismiss: Option<EventHandler<()>>,
    title: String,
    #[props(default)] description: Option<String>,
    #[props(default)] icon: Option<IconName>,
    #[props(default)] footer: Option<Element>,
    #[props(default = 440.0)] max_width_px: f64,
    children: Element,
) -> Element {
    let trap_id = use_dialog_focus_trap(is_open);
    let (mounted, closing) = use_presence(is_open, 170);
    if !mounted {
        return rsx! {};
    }
    let safe_max_w = max_width_px.clamp(320.0, 960.0);
    let scrim_cls = if closing { "cw-modal-scrim cw-scrim-out" } else { "cw-modal-scrim cw-anim-fade" };
    let win_cls = if closing { "cw-window cw-window-pop-out cw-stack-md" } else { "cw-window cw-anim-pop cw-stack-md" };

    rsx! {
        div {
            "data-cw-trap-id": "{trap_id}",
            "data-cw-focus-trap": "true",
            "data-closing": "{closing}",
            class: "cw-modal-overlay",
            style: if closing { "pointer-events:none;" } else { "" },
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
                aria_modal: "true",
                aria_label: "{title}",
                class: "{win_cls}",
                style: "position:relative;z-index:10;width:100%;max-width:{safe_max_w:.0}px;border-radius:24px;padding:22px 24px;",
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
