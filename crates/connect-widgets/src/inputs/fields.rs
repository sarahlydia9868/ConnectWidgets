use dioxus::prelude::*;

use crate::icons::{Icon, IconName};

#[component]
pub fn TextBox(
    #[props(default)] label: Option<String>,
    #[props(default)] placeholder: String,
    value: String,
    on_change: EventHandler<String>,
    #[props(default)] helper_text: Option<String>,
    #[props(default)] error_text: Option<String>,
    #[props(default)] left_icon: Option<IconName>,
    #[props(default = false)] clearable: bool,
    #[props(default = false)] disabled: bool,
) -> Element {
    let has_error = error_text.is_some();
    let show_clear = clearable && !value.is_empty() && !disabled;
    let wrap_style = if has_error {
        "border-color: rgba(251, 113, 133, 0.7);"
    } else if disabled {
        "opacity: 0.45; cursor: not-allowed;"
    } else {
        ""
    };
    let aria = label.clone().unwrap_or_else(|| placeholder.clone());

    rsx! {
        div {
            class: "cw-stack-xs cw-w-full",
            if let Some(lbl) = &label {
                label { class: "cw-field-label", "{lbl}" }
            }
            div {
                "data-invalid": "{has_error}",
                class: "cw-input-surface cw-input-wrap",
                style: "{wrap_style}",
                if let Some(ic) = left_icon {
                    Icon { name: ic, size: 15, class: "cw-text-subtle".to_string() }
                }
                input {
                    r#type: "text",
                    disabled: disabled,
                    placeholder: "{placeholder}",
                    value: "{value}",
                    aria_label: "{aria}",
                    class: "cw-input-bare",
                    oninput: move |evt| on_change.call(evt.value()),
                }
                if show_clear {
                    button {
                        r#type: "button",
                        aria_label: "Clear text",
                        class: "cw-text-subtle cw-anim-pop",
                        style: "cursor:pointer;display:flex;padding:2px;",
                        onclick: move |_| on_change.call(String::new()),
                        Icon { name: IconName::X, size: 14 }
                    }
                }
            }
            if let Some(err) = &error_text {
                p { class: "cw-text-xs cw-anim-fade", style: "color:#fb7185;", "{err}" }
            } else if let Some(help) = &helper_text {
                p { class: "cw-text-xs cw-text-muted", "{help}" }
            }
        }
    }
}

#[component]
pub fn PasswordBox(
    #[props(default)] label: Option<String>,
    #[props(default = "Enter password...".to_string())] placeholder: String,
    value: String,
    on_change: EventHandler<String>,
    #[props(default)] helper_text: Option<String>,
    #[props(default)] left_icon: Option<IconName>,
    #[props(default = false)] disabled: bool,
) -> Element {
    let mut revealed = use_signal(|| false);
    let is_revealed = revealed();
    let wrap_style = if disabled {
        "opacity:0.45;cursor:not-allowed;"
    } else {
        ""
    };
    let input_type = if is_revealed { "text" } else { "password" };
    let toggle_label = if is_revealed {
        "Hide password"
    } else {
        "Reveal password"
    };
    let aria = label.clone().unwrap_or_else(|| placeholder.clone());

    rsx! {
        div {
            class: "cw-stack-xs cw-w-full",
            if let Some(lbl) = &label {
                label { class: "cw-field-label", "{lbl}" }
            }
            div {
                class: "cw-input-surface cw-input-wrap",
                style: "{wrap_style}",
                if let Some(ic) = left_icon {
                    Icon { name: ic, size: 15, class: "cw-text-subtle".to_string() }
                }
                input {
                    r#type: "{input_type}",
                    disabled: disabled,
                    placeholder: "{placeholder}",
                    value: "{value}",
                    aria_label: "{aria}",
                    class: "cw-input-bare",
                    oninput: move |evt| on_change.call(evt.value()),
                }
                button {
                    r#type: "button",
                    disabled: disabled,
                    aria_label: "{toggle_label}",
                    class: "cw-text-muted",
                    style: "cursor:pointer;display:flex;padding:2px;",
                    onclick: move |_| revealed.set(!is_revealed),
                    Icon {
                        name: if is_revealed { IconName::EyeOff } else { IconName::Eye },
                        size: 15,
                    }
                }
            }
            if let Some(help) = &helper_text {
                p { class: "cw-text-xs cw-text-muted", "{help}" }
            }
        }
    }
}

#[component]
pub fn SearchBox(
    #[props(default = "Search...".to_string())] placeholder: String,
    value: String,
    on_change: EventHandler<String>,
    #[props(default = false)] disabled: bool,
) -> Element {
    rsx! {
        TextBox {
            placeholder: placeholder,
            value: value,
            on_change: on_change,
            left_icon: Some(IconName::Search),
            clearable: true,
            disabled: disabled,
        }
    }
}

#[component]
pub fn TextArea(
    #[props(default)] label: Option<String>,
    #[props(default)] placeholder: String,
    value: String,
    on_change: EventHandler<String>,
    #[props(default)] max_length: Option<usize>,
    #[props(default = false)] show_count: bool,
    #[props(default = false)] disabled: bool,
) -> Element {
    let char_count = value.chars().count();
    let count_text = match max_length {
        Some(max) => format!("{char_count} / {max}"),
        None => format!("{char_count}"),
    };

    rsx! {
        div {
            class: "cw-stack-xs cw-w-full",
            if label.is_some() || show_count {
                div {
                    class: "cw-row-between",
                    if let Some(lbl) = &label {
                        label { class: "cw-field-label", "{lbl}" }
                    } else {
                        span {}
                    }
                    if show_count {
                        span {
                            class: "cw-mono cw-text-xs cw-text-subtle",
                            "{count_text}"
                        }
                    }
                }
            }
            textarea {
                disabled: disabled,
                placeholder: "{placeholder}",
                value: "{value}",
                class: "cw-input-surface cw-textarea",
                oninput: move |evt| {
                    let mut next = evt.value();
                    if let Some(limit) = max_length {
                        if next.chars().count() > limit {
                            next = next.chars().take(limit).collect();
                        }
                    }
                    on_change.call(next);
                },
            }
        }
    }
}
