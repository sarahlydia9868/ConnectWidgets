use dioxus::prelude::*;

use crate::icons::{Icon, IconName};

#[component]
pub fn ToggleSwitch(
    checked: bool,
    on_toggle: EventHandler<bool>,
    #[props(default = false)] small: bool,
    #[props(default = false)] disabled: bool,
    #[props(default)] on_label: Option<String>,
    #[props(default)] off_label: Option<String>,
    #[props(default)] aria_label: Option<String>,
) -> Element {
    let status_text = if checked {
        on_label.clone()
    } else {
        off_label.clone()
    };

    rsx! {
        label {
            class: "cw-row",
            style: if disabled { "opacity:0.45;cursor:not-allowed;" } else { "cursor:pointer;user-select:none;" },
            button {
                r#type: "button",
                role: "switch",
                aria_checked: "{checked}",
                aria_label: aria_label.unwrap_or_else(|| "Toggle switch".to_string()),
                disabled: disabled,
                "data-checked": "{checked}",
                "data-sm": "{small}",
                class: "cw-switch-track",
                onclick: move |_| {
                    if !disabled {
                        on_toggle.call(!checked);
                    }
                },
                span { class: "cw-switch-thumb" }
            }
            if let Some(text) = status_text {
                span {
                    class: "cw-text-sm cw-text-muted",
                    style: "font-weight: 500;",
                    "{text}"
                }
            }
        }
    }
}

#[component]
pub fn ToggleSwitchRow(
    title: String,
    #[props(default)] subtitle: Option<String>,
    checked: bool,
    on_toggle: EventHandler<bool>,
    #[props(default = false)] disabled: bool,
) -> Element {
    rsx! {
        div {
            class: "cw-row-between",
            div {
                class: "cw-stack-xs",
                div {
                    class: "cw-text-sm cw-text-fg",
                    style: "font-weight: 700;",
                    "{title}"
                }
                if let Some(sub) = subtitle {
                    p { class: "cw-text-xs cw-text-muted", "{sub}" }
                }
            }
            ToggleSwitch {
                checked: checked,
                on_toggle: on_toggle,
                disabled: disabled,
                aria_label: Some(title),
            }
        }
    }
}

#[component]
pub fn Checkbox(
    checked: bool,
    #[props(default = false)] indeterminate: bool,
    on_change: EventHandler<bool>,
    #[props(default)] label: Option<String>,
    #[props(default)] description: Option<String>,
    #[props(default = false)] disabled: bool,
) -> Element {
    let active = checked || indeterminate;
    let aria_val = if indeterminate {
        "mixed"
    } else if checked {
        "true"
    } else {
        "false"
    };
    let box_cls = if active {
        "cw-checkbox-box cw-btn-accent"
    } else {
        "cw-checkbox-box cw-input-surface"
    };

    rsx! {
        label {
            class: "cw-row",
            style: if disabled {
                "align-items:flex-start;opacity:0.45;cursor:not-allowed;"
            } else {
                "align-items:flex-start;cursor:pointer;user-select:none;"
            },
            button {
                r#type: "button",
                role: "checkbox",
                aria_checked: "{aria_val}",
                aria_label: label.clone().unwrap_or_else(|| "Checkbox".to_string()),
                disabled: disabled,
                class: "{box_cls}",
                onclick: move |_| {
                    if !disabled {
                        on_change.call(!checked);
                    }
                },
                if indeterminate {
                    Icon { name: IconName::Minus, size: 13, class: "cw-anim-pop".to_string() }
                } else if checked {
                    Icon { name: IconName::Check, size: 13, class: "cw-anim-pop".to_string() }
                }
            }
            if label.is_some() || description.is_some() {
                span {
                    class: "cw-stack-xs",
                    if let Some(lbl) = &label {
                        span {
                            class: "cw-text-sm cw-text-fg",
                            style: "font-weight: 500;",
                            "{lbl}"
                        }
                    }
                    if let Some(desc) = &description {
                        span { class: "cw-text-xs cw-text-muted", "{desc}" }
                    }
                }
            }
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RadioOption {
    pub value: String,
    pub label: String,
    pub description: Option<String>,
    pub disabled: bool,
}

impl RadioOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            description: None,
            disabled: false,
        }
    }

    pub fn with_description(mut self, desc: impl Into<String>) -> Self {
        self.description = Some(desc.into());
        self
    }
}

#[component]
pub fn RadioGroup(
    #[props(default)] label: Option<String>,
    options: Vec<RadioOption>,
    value: String,
    on_change: EventHandler<String>,
    #[props(default = false)] horizontal: bool,
) -> Element {
    rsx! {
        div {
            role: "radiogroup",
            class: "cw-stack-sm",
            if let Some(lbl) = label {
                div { class: "cw-label-caps", "{lbl}" }
            }
            div {
                class: if horizontal { "cw-row-wrap" } else { "cw-stack-sm" },
                for opt in options.iter() {
                    {
                        let selected = opt.value == value;
                        let (opt_val, key_val) = (opt.value.clone(), opt.value.clone());
                        let opt_lbl = opt.label.clone();
                        let opt_desc = opt.description.clone();
                        let opt_disabled = opt.disabled;
                        let circle_cls = if selected {
                            "cw-radio-circle"
                        } else {
                            "cw-radio-circle cw-input-surface"
                        };
                        rsx! {
                            label {
                                key: "{key_val}",
                                class: "cw-row",
                                style: if opt_disabled {
                                    "align-items:flex-start;opacity:0.45;cursor:not-allowed;"
                                } else {
                                    "align-items:flex-start;cursor:pointer;user-select:none;"
                                },
                                button {
                                    r#type: "button",
                                    role: "radio",
                                    aria_checked: "{selected}",
                                    aria_label: "{opt_lbl}",
                                    disabled: opt_disabled,
                                    "data-selected": "{selected}",
                                    class: "{circle_cls}",
                                    onclick: move |_| {
                                        if !opt_disabled {
                                            on_change.call(opt_val.clone());
                                        }
                                    },
                                }
                                span {
                                    class: "cw-stack-xs",
                                    span {
                                        class: "cw-text-sm cw-text-fg",
                                        style: "font-weight: 500;",
                                        "{opt_lbl}"
                                    }
                                    if let Some(desc) = opt_desc {
                                        span { class: "cw-text-xs cw-text-muted", "{desc}" }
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
