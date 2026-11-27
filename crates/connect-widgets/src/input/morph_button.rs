use dioxus::prelude::*;

use super::button::ControlSize;
use crate::icons::{Icon, IconName};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum MorphButtonState {
    #[default]
    Idle,
    Loading,
    Success,
    Error,
}

impl MorphButtonState {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Loading => "loading",
            Self::Success => "success",
            Self::Error => "error",
        }
    }

    pub const fn is_busy(self) -> bool {
        matches!(self, Self::Loading)
    }
}

#[component]
pub fn MorphingButton(
    #[props(default)] state: MorphButtonState,
    #[props(default = "Run Action".to_string())] idle_label: String,
    #[props(default = "Processing...".to_string())] loading_label: String,
    #[props(default = "Completed".to_string())] success_label: String,
    #[props(default = "Failed · Retry".to_string())] error_label: String,
    #[props(default)] idle_icon: Option<IconName>,
    #[props(default)] size: ControlSize,
    #[props(default = false)] disabled: bool,
    #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
) -> Element {
    let is_disabled = disabled || state.is_busy();
    let label = match state {
        MorphButtonState::Idle => &idle_label,
        MorphButtonState::Loading => &loading_label,
        MorphButtonState::Success => &success_label,
        MorphButtonState::Error => &error_label,
    };
    let state_key = state.as_str();
    let icon_px = match size {
        ControlSize::Sm => 14,
        ControlSize::Md => 16,
        ControlSize::Lg => 18,
    };

    rsx! {
        button {
            r#type: "button",
            disabled: is_disabled,
            aria_busy: "{state.is_busy()}",
            aria_live: "polite",
            "data-state": "{state_key}",
            class: "cw-btn {size.btn_class()} cw-morph-btn",
            onclick: move |evt| {
                if !is_disabled {
                    if let Some(cb) = &onclick {
                        cb.call(evt);
                    }
                }
            },
            span {
                key: "icon-{state_key}",
                class: "cw-morph-icon cw-anim-pop",
                match state {
                    MorphButtonState::Idle => rsx! {
                        if let Some(ic) = idle_icon {
                            Icon { name: ic, size: icon_px }
                        } else {
                            Icon { name: IconName::Sparkles, size: icon_px }
                        }
                    },
                    MorphButtonState::Loading => rsx! {
                        svg {
                            "aria-label": "Loading",
                            view_box: "0 0 24 24",
                            width: "{icon_px}",
                            height: "{icon_px}",
                            fill: "none",
                            class: "cw-spin",
                            circle {
                                cx: "12",
                                cy: "12",
                                r: "9",
                                stroke: "currentColor",
                                stroke_opacity: "0.25",
                                stroke_width: "2.6",
                            }
                            path {
                                d: "M21 12a9 9 0 0 0-9-9",
                                stroke: "currentColor",
                                stroke_width: "2.6",
                                stroke_linecap: "round",
                            }
                        }
                    },
                    MorphButtonState::Success => rsx! {
                        Icon { name: IconName::CheckCircle, size: icon_px }
                    },
                    MorphButtonState::Error => rsx! {
                        Icon { name: IconName::AlertTriangle, size: icon_px }
                    },
                }
            }
            span {
                key: "lbl-{state_key}",
                class: "cw-anim-fade",
                "{label}"
            }
        }
    }
}
