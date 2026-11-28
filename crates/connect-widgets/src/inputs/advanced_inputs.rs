use dioxus::prelude::*;

use crate::icons::{Icon, IconName};

#[component]
pub fn TagChip(
    label: String,
    #[props(default = false)] selected: bool,
    #[props(default)] on_remove: Option<EventHandler<MouseEvent>>,
) -> Element {
    let chip_cls = if selected {
        "cw-btn-accent cw-row cw-text-xs"
    } else {
        "cw-card cw-row cw-text-xs cw-text-fg"
    };

    rsx! {
        span {
            class: "{chip_cls}",
            style: "display:inline-flex;padding:4px 11px;border-radius:999px;font-weight:600;gap:6px;",
            span { "{label}" }
            if let Some(rm) = &on_remove {
                {
                    let rm_handler = *rm;
                    rsx! {
                        button {
                            r#type: "button",
                            aria_label: "Remove {label}",
                            class: "cw-text-muted",
                            style: "display:flex;cursor:pointer;padding:1px;",
                            onclick: move |evt| rm_handler.call(evt),
                            Icon { name: IconName::X, size: 12 }
                        }
                    }
                }
            }
        }
    }
}

pub fn normalize_range_bounds(low: f64, high: f64, min: f64, max: f64) -> (f64, f64) {
    let safe_max = max.max(min);
    let clamped_low = low.clamp(min, safe_max);
    let clamped_high = high.clamp(clamped_low, safe_max);
    (clamped_low, clamped_high)
}

pub fn try_append_tag(
    existing: &[String],
    candidate: &str,
    max_tags: Option<usize>,
    allow_duplicates: bool,
) -> Option<Vec<String>> {
    let cleaned = candidate.trim().trim_matches(',').trim();
    if cleaned.is_empty() {
        return None;
    }
    if let Some(limit) = max_tags {
        if existing.len() >= limit {
            return None;
        }
    }
    if !allow_duplicates
        && existing
            .iter()
            .any(|t| t.eq_ignore_ascii_case(cleaned))
    {
        return None;
    }
    let mut updated = existing.to_vec();
    updated.push(cleaned.to_string());
    Some(updated)
}

pub fn sanitize_pin_value(raw: &str, length: usize, numeric_only: bool) -> String {
    let cap = length.max(1);
    raw.chars()
        .filter(|ch| {
            if numeric_only {
                ch.is_ascii_digit()
            } else {
                ch.is_ascii_alphanumeric()
            }
        })
        .map(|ch| ch.to_ascii_uppercase())
        .take(cap)
        .collect()
}

#[component]
pub fn RangeSlider(
    #[props(default)] label: Option<String>,
    #[props(default)] value_label: Option<String>,
    #[props(default = 0.0)] min: f64,
    #[props(default = 100.0)] max: f64,
    #[props(default = 1.0)] step: f64,
    value: (f64, f64),
    on_change: EventHandler<(f64, f64)>,
    #[props(default = false)] disabled: bool,
) -> Element {
    let (low, high) = normalize_range_bounds(value.0, value.1, min, max);
    let span = (max - min).max(f64::EPSILON);
    let low_pct = ((low - min) / span * 100.0).clamp(0.0, 100.0);
    let high_pct = ((high - min) / span * 100.0).clamp(low_pct, 100.0);
    let fill_pct = (high_pct - low_pct).max(0.0);
    let low_z = if low >= max - step { 4 } else { 3 };
    let aria_prefix = label.clone().unwrap_or_else(|| "Range".to_string());

    rsx! {
        div {
            class: "cw-stack-xs cw-w-full",
            style: if disabled { "opacity:0.45;" } else { "" },
            if label.is_some() || value_label.is_some() {
                div {
                    class: "cw-row-between cw-text-xs",
                    if let Some(lbl) = &label {
                        span { class: "cw-text-muted", style: "font-weight:600;", "{lbl}" }
                    } else {
                        span {}
                    }
                    if let Some(val_lbl) = &value_label {
                        span { class: "cw-mono cw-text-accent", style: "font-weight:700;", "{val_lbl}" }
                    }
                }
            }
            div {
                style: "position:relative;height:22px;display:flex;align-items:center;width:100%;",
                div {
                    style: "height:5px;width:100%;border-radius:999px;background:var(--cw-border-strong);",
                }
                div {
                    style: "position:absolute;left:{low_pct:.2}%;width:{fill_pct:.2}%;height:5px;border-radius:999px;\
                            background:linear-gradient(90deg,var(--cw-accent-primary),var(--cw-accent-light));pointer-events:none;",
                }
                input {
                    r#type: "range",
                    min: "{min}",
                    max: "{max}",
                    step: "{step}",
                    value: "{low}",
                    disabled: disabled,
                    aria_label: "{aria_prefix} minimum",
                    class: "cw-dual-range",
                    style: "z-index:{low_z};",
                    oninput: move |evt| {
                        if let Ok(parsed) = evt.value().parse::<f64>() {
                            on_change.call((parsed.clamp(min, high), high));
                        }
                    },
                }
                input {
                    r#type: "range",
                    min: "{min}",
                    max: "{max}",
                    step: "{step}",
                    value: "{high}",
                    disabled: disabled,
                    aria_label: "{aria_prefix} maximum",
                    class: "cw-dual-range",
                    style: "z-index:3;",
                    oninput: move |evt| {
                        if let Ok(parsed) = evt.value().parse::<f64>() {
                            on_change.call((low, parsed.clamp(low, max)));
                        }
                    },
                }
            }
        }
    }
}

#[component]
pub fn TagInput(
    #[props(default)] label: Option<String>,
    #[props(default = "Add tag and press Enter...".to_string())] placeholder: String,
    tags: Vec<String>,
    on_change: EventHandler<Vec<String>>,
    #[props(default)] max_tags: Option<usize>,
    #[props(default = false)] allow_duplicates: bool,
    #[props(default = false)] disabled: bool,
) -> Element {
    let mut draft = use_signal(String::new);
    let at_limit = max_tags.is_some_and(|m| tags.len() >= m);
    let key_tags = tags.clone();
    let input_tags = tags.clone();

    rsx! {
        div {
            class: "cw-stack-xs cw-w-full",
            if label.is_some() || max_tags.is_some() {
                div {
                    class: "cw-row-between",
                    if let Some(lbl) = &label {
                        label { class: "cw-field-label", "{lbl}" }
                    } else {
                        span {}
                    }
                    if let Some(limit) = max_tags {
                        span {
                            class: "cw-mono cw-text-xs cw-text-subtle",
                            "{tags.len()} / {limit}"
                        }
                    }
                }
            }
            div {
                class: "cw-input-surface cw-row-wrap",
                style: if disabled {
                    "min-height:42px;padding:6px 10px;border-radius:14px;gap:6px;opacity:0.45;cursor:not-allowed;"
                } else {
                    "min-height:42px;padding:6px 10px;border-radius:14px;gap:6px;"
                },
                for (idx, tag) in tags.iter().enumerate() {
                    {
                        let tag_lbl = tag.clone();
                        let current_list = tags.clone();
                        rsx! {
                            TagChip {
                                key: "{tag_lbl}-{idx}",
                                label: tag_lbl,
                                on_remove: if disabled {
                                    None
                                } else {
                                    Some(EventHandler::new(move |_| {
                                        let mut updated = current_list.clone();
                                        if idx < updated.len() {
                                            updated.remove(idx);
                                            on_change.call(updated);
                                        }
                                    }))
                                },
                            }
                        }
                    }
                }
                if !at_limit {
                    input {
                        r#type: "text",
                        disabled: disabled,
                        value: "{draft}",
                        placeholder: if tags.is_empty() { "{placeholder}" } else { "" },
                        aria_label: label.unwrap_or_else(|| "Tag input".to_string()),
                        class: "cw-input-bare",
                        style: "min-width:120px;height:26px;",
                        oninput: move |evt| {
                            let val = evt.value();
                            if val.ends_with(',') {
                                if let Some(updated) =
                                    try_append_tag(&input_tags, &val, max_tags, allow_duplicates)
                                {
                                    on_change.call(updated);
                                }
                                draft.set(String::new());
                            } else {
                                draft.set(val);
                            }
                        },
                        onkeydown: move |evt| {
                            match evt.key() {
                                Key::Enter => {
                                    let current_draft = draft();
                                    if !current_draft.trim().is_empty() {
                                        evt.prevent_default();
                                        if let Some(updated) = try_append_tag(
                                            &key_tags,
                                            &current_draft,
                                            max_tags,
                                            allow_duplicates,
                                        ) {
                                            on_change.call(updated);
                                        }
                                        draft.set(String::new());
                                    }
                                }
                                Key::Backspace => {
                                    if draft().is_empty() && !key_tags.is_empty() {
                                        evt.prevent_default();
                                        let mut updated = key_tags.clone();
                                        updated.pop();
                                        on_change.call(updated);
                                    }
                                }
                                _ => {}
                            }
                        },
                    }
                }
            }
        }
    }
}

#[component]
pub fn PinInput(
    #[props(default)] label: Option<String>,
    #[props(default = 6)] length: usize,
    value: String,
    on_change: EventHandler<String>,
    #[props(default = false)] masked: bool,
    #[props(default = true)] numeric_only: bool,
    #[props(default = false)] disabled: bool,
) -> Element {
    let mut focused = use_signal(|| false);
    let cells = length.clamp(3, 8);
    let clean = sanitize_pin_value(&value, cells, numeric_only);
    let chars: Vec<char> = clean.chars().collect();
    let active_slot = chars.len().min(cells - 1);
    let is_focused = focused() && !disabled;
    let aria = label
        .clone()
        .unwrap_or_else(|| "Verification code".to_string());

    rsx! {
        div {
            class: "cw-stack-xs",
            if let Some(lbl) = &label {
                span { class: "cw-field-label", "{lbl}" }
            }
            label {
                style: if disabled {
                    "position:relative;display:inline-flex;gap:8px;opacity:0.45;cursor:not-allowed;"
                } else {
                    "position:relative;display:inline-flex;gap:8px;cursor:text;"
                },
                input {
                    r#type: "text",
                    inputmode: if numeric_only { "numeric" } else { "text" },
                    autocomplete: "one-time-code",
                    maxlength: "{cells}",
                    disabled: disabled,
                    value: "{clean}",
                    aria_label: "{aria}",
                    style: "position:absolute;inset:0;opacity:0;width:100%;height:100%;cursor:inherit;",
                    onfocus: move |_| focused.set(true),
                    onblur: move |_| focused.set(false),
                    oninput: move |evt| {
                        let next = sanitize_pin_value(&evt.value(), cells, numeric_only);
                        on_change.call(next);
                    },
                }
                for idx in 0..cells {
                    {
                        let ch_opt = chars.get(idx).copied();
                        let is_active = is_focused && idx == active_slot;
                        let cell_style = if is_active {
                            "width:40px;height:44px;border-radius:12px;display:flex;align-items:center;justify-content:center;\
                             font-size:16px;font-weight:800;border-color:var(--cw-accent-border);\
                             box-shadow:0 0 0 3px rgba(var(--cw-accent-rgb),0.2);"
                        } else if ch_opt.is_some() {
                            "width:40px;height:44px;border-radius:12px;display:flex;align-items:center;justify-content:center;\
                             font-size:16px;font-weight:800;border-color:rgba(var(--cw-accent-border-rgb),0.48);"
                        } else {
                            "width:40px;height:44px;border-radius:12px;display:flex;align-items:center;justify-content:center;\
                             font-size:16px;font-weight:800;"
                        };
                        let display_text = match (ch_opt, masked) {
                            (Some(_), true) => "•".to_string(),
                            (Some(c), false) => c.to_string(),
                            (None, _) => String::new(),
                        };
                        rsx! {
                            span {
                                key: "{idx}",
                                aria_hidden: "true",
                                class: "cw-input-surface cw-mono cw-text-fg",
                                style: "{cell_style}",
                                if !display_text.is_empty() {
                                    "{display_text}"
                                } else if is_active {
                                    span {
                                        style: "width:2px;height:18px;border-radius:2px;background:var(--cw-accent-primary);",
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
