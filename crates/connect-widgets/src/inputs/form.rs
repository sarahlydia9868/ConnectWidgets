use dioxus::prelude::*;

use crate::icons::{Icon, IconName};

#[derive(Clone, PartialEq, Debug)]
pub enum ValidationRule {
    Required(String),
    MinLength { min: usize, message: String },
    MaxLength { max: usize, message: String },
    Email(String),
    NumberRange { min: f64, max: f64, message: String },
}

impl ValidationRule {
    pub fn required() -> Self {
        Self::Required("Required field".to_string())
    }

    pub fn required_msg(message: impl Into<String>) -> Self {
        Self::Required(message.into())
    }

    pub fn min_len(min: usize) -> Self {
        Self::MinLength {
            min,
            message: format!("Minimum {min} characters"),
        }
    }

    pub fn max_len(max: usize) -> Self {
        Self::MaxLength {
            max,
            message: format!("Maximum {max} characters"),
        }
    }

    pub fn email() -> Self {
        Self::Email("Enter a valid email address".to_string())
    }

    pub fn range(min: f64, max: f64) -> Self {
        Self::NumberRange {
            min,
            max,
            message: format!("Must be between {min} and {max}"),
        }
    }
}

fn is_plausible_email(raw: &str) -> bool {
    let trimmed = raw.trim();
    let Some((local, domain)) = trimmed.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !local.contains(' ')
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !domain.contains(' ')
}

/// Evaluates `rules` sequentially against `value`, returning `Some(error)` on the first failure.
pub fn validate_field(value: &str, rules: &[ValidationRule]) -> Option<String> {
    let trimmed = value.trim();
    for rule in rules {
        match rule {
            ValidationRule::Required(msg) => {
                if trimmed.is_empty() {
                    return Some(msg.clone());
                }
            }
            ValidationRule::MinLength { min, message } => {
                if !trimmed.is_empty() && value.chars().count() < *min {
                    return Some(message.clone());
                }
            }
            ValidationRule::MaxLength { max, message } => {
                if value.chars().count() > *max {
                    return Some(message.clone());
                }
            }
            ValidationRule::Email(msg) => {
                if !trimmed.is_empty() && !is_plausible_email(trimmed) {
                    return Some(msg.clone());
                }
            }
            ValidationRule::NumberRange { min, max, message } => {
                if !trimmed.is_empty() {
                    match trimmed.parse::<f64>() {
                        Ok(n) if n >= *min && n <= *max => {}
                        _ => return Some(message.clone()),
                    }
                }
            }
        }
    }
    None
}

/// Batch-validates `(field_id, value, rules)` tuples and returns `(field_id, error_message)` pairs.
pub fn validate_form_fields(entries: &[(&str, &str, &[ValidationRule])]) -> Vec<(String, String)> {
    let mut errors = Vec::new();
    for (id, value, rules) in entries {
        if let Some(err) = validate_field(value, rules) {
            errors.push(((*id).to_string(), err));
        }
    }
    errors
}

#[component]
pub fn Form(
    on_submit: EventHandler<()>,
    #[props(default)] error_summary: Option<String>,
    #[props(default)] footer: Option<Element>,
    #[props(default)] class: String,
    children: Element,
) -> Element {
    rsx! {
        form {
            novalidate: true,
            class: "cw-stack-md cw-w-full {class}",
            onsubmit: move |evt| {
                evt.prevent_default();
                on_submit.call(());
            },
            if let Some(summary) = error_summary {
                div {
                    role: "alert",
                    class: "cw-row cw-text-xs",
                    style: "padding:9px 12px;border-radius:12px;background:rgba(244,63,94,0.12);\
                            border:1px solid rgba(251,113,133,0.45);color:var(--cw-status-danger);gap:8px;font-weight:600;",
                    Icon { name: IconName::AlertTriangle, size: 14 }
                    span { "{summary}" }
                }
            }
            {children}
            if let Some(ft) = footer {
                div {
                    class: "cw-row-wrap",
                    style: "justify-content:flex-end;gap:10px;padding-top:4px;",
                    {ft}
                }
            }
        }
    }
}

#[component]
pub fn FormField(
    label: String,
    #[props(default = false)] required: bool,
    #[props(default)] error: Option<String>,
    #[props(default)] hint: Option<String>,
    children: Element,
) -> Element {
    let is_invalid = error.is_some();

    rsx! {
        div {
            "data-invalid": "{is_invalid}",
            class: "cw-form-field cw-stack-xs cw-w-full",
            div {
                class: "cw-row",
                style: "gap:4px;",
                span { class: "cw-field-label", "{label}" }
                if required {
                    span {
                        aria_hidden: "true",
                        style: "color:var(--cw-status-danger);font-weight:800;font-size:12px;",
                        "*"
                    }
                }
            }
            {children}
            if let Some(err_msg) = error {
                span {
                    role: "alert",
                    class: "cw-text-xs",
                    style: "color:var(--cw-status-danger);font-weight:600;",
                    "{err_msg}"
                }
            } else if let Some(hint_msg) = hint {
                span {
                    class: "cw-text-xs cw-text-muted",
                    "{hint_msg}"
                }
            }
        }
    }
}
