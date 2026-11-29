use dioxus::prelude::*;

use crate::feedback::{BadgeSeverity, InfoBadge};
use crate::icons::{Icon, IconName};
use crate::inputs::{Button, ButtonVariant, ControlSize};

#[component]
pub fn AnnouncementBar(
    #[props(default = true)] is_open: bool,
    #[props(default)] badge: Option<String>,
    message: String,
    #[props(default)] action_label: Option<String>,
    #[props(default)] on_action: Option<EventHandler<()>>,
    #[props(default)] on_dismiss: Option<EventHandler<()>>,
) -> Element {
    if !is_open {
        return rsx! {};
    }

    rsx! {
        div {
            role: "banner",
            aria_label: "Announcement banner",
            class: "cw-announce-bar cw-flyout cw-anim-fade",
            div {
                class: "cw-row",
                style: "gap:10px;flex:1 1 180px;min-width:0;align-items:center;",
                if let Some(b) = badge {
                    span {
                        style: "flex-shrink:0;display:inline-flex;",
                        InfoBadge { value: b, severity: BadgeSeverity::Accent }
                    }
                }
                span {
                    class: "cw-text-xs cw-text-fg",
                    style: "font-weight:600;line-height:1.4;min-width:0;",
                    "{message}"
                }
            }
            div {
                class: "cw-row",
                style: "gap:6px;flex-shrink:0;margin-left:auto;",
                if let Some(lbl) = action_label {
                    Button {
                        size: ControlSize::Sm,
                        variant: ButtonVariant::Accent,
                        onclick: move |_| {
                            if let Some(cb) = &on_action {
                                cb.call(());
                            }
                        },
                        "{lbl}"
                    }
                }
                if let Some(dismiss_cb) = on_dismiss {
                    button {
                        r#type: "button",
                        aria_label: "Dismiss announcement",
                        class: "cw-btn-subtle",
                        style: "width:26px;height:26px;border-radius:999px;display:inline-flex;align-items:center;justify-content:center;cursor:pointer;",
                        onclick: move |_| dismiss_cb.call(()),
                        Icon { name: IconName::X, size: 13 }
                    }
                }
            }
        }
    }
}
