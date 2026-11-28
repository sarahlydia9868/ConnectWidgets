use dioxus::prelude::*;

use crate::inputs::ToggleSwitch;

#[derive(Clone, Debug, PartialEq)]
pub enum PropFieldValue {
    Bool(bool),
    Number {
        value: f64,
        min: f64,
        max: f64,
        step: f64,
    },
    Text(String),
    Enum {
        value: String,
        options: Vec<String>,
    },
    ColorHex(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct PropGridRow {
    pub id: String,
    pub group: String,
    pub label: String,
    pub value: PropFieldValue,
}

impl PropGridRow {
    pub fn bool(
        id: impl Into<String>,
        group: impl Into<String>,
        label: impl Into<String>,
        val: bool,
    ) -> Self {
        Self {
            id: id.into(),
            group: group.into(),
            label: label.into(),
            value: PropFieldValue::Bool(val),
        }
    }

    pub fn number(
        id: impl Into<String>,
        group: impl Into<String>,
        label: impl Into<String>,
        value: f64,
        min: f64,
        max: f64,
        step: f64,
    ) -> Self {
        Self {
            id: id.into(),
            group: group.into(),
            label: label.into(),
            value: PropFieldValue::Number {
                value,
                min,
                max,
                step,
            },
        }
    }

    pub fn text(
        id: impl Into<String>,
        group: impl Into<String>,
        label: impl Into<String>,
        val: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            group: group.into(),
            label: label.into(),
            value: PropFieldValue::Text(val.into()),
        }
    }

    pub fn choice(
        id: impl Into<String>,
        group: impl Into<String>,
        label: impl Into<String>,
        val: impl Into<String>,
        options: Vec<&str>,
    ) -> Self {
        Self {
            id: id.into(),
            group: group.into(),
            label: label.into(),
            value: PropFieldValue::Enum {
                value: val.into(),
                options: options.into_iter().map(str::to_string).collect(),
            },
        }
    }

    pub fn color(
        id: impl Into<String>,
        group: impl Into<String>,
        label: impl Into<String>,
        hex: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            group: group.into(),
            label: label.into(),
            value: PropFieldValue::ColorHex(hex.into()),
        }
    }
}

/// Groups property row indices by category name while preserving first-seen group order.
pub fn group_property_rows(rows: &[PropGridRow]) -> Vec<(String, Vec<usize>)> {
    let mut groups: Vec<(String, Vec<usize>)> = Vec::new();
    for (idx, row) in rows.iter().enumerate() {
        if let Some((_, list)) = groups.iter_mut().find(|(g, _)| g == &row.group) {
            list.push(idx);
        } else {
            groups.push((row.group.clone(), vec![idx]));
        }
    }
    groups
}

#[component]
pub fn PropertyGridEditor(
    #[props(default = "Object Inspector".to_string())] title: String,
    rows: Vec<PropGridRow>,
    on_change: EventHandler<Vec<PropGridRow>>,
    #[props(default)] class: String,
) -> Element {
    let mut collapsed_groups: Signal<Vec<String>> = use_signal(Vec::new);
    let grouped = group_property_rows(&rows);
    let count_badge = format!("{} props", rows.len());

    rsx! {
        div {
            class: "cw-propgrid-card {class}",
            role: "region",
            "aria-label": "{title}",
            div {
                class: "cw-row-between",
                span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "{title}" }
                span { class: "cw-mono cw-text-xs cw-text-muted", "{count_badge}" }
            }
            for (group_name, indices) in grouped {
                {
                    let is_collapsed = collapsed_groups.read().contains(&group_name);
                    let chevron = if is_collapsed { "▸" } else { "▾" };
                    let g_toggle = group_name.clone();
                    let hdr_text = format!("{chevron} {group_name}");
                    let grp_cnt = format!("{}", indices.len());
                    rsx! {
                        div {
                            key: "grp-{group_name}",
                            class: "cw-propgrid-group",
                            button {
                                r#type: "button",
                                class: "cw-propgrid-group-hdr",
                                onclick: move |_| {
                                    let mut cg = collapsed_groups.write();
                                    if let Some(pos) = cg.iter().position(|x| x == &g_toggle) {
                                        cg.remove(pos);
                                    } else {
                                        cg.push(g_toggle.clone());
                                    }
                                },
                                span { "{hdr_text}" }
                                span { class: "cw-mono cw-text-muted", "{grp_cnt}" }
                            }
                            if !is_collapsed {
                                for idx in indices {
                                    {
                                        let row = rows[idx].clone();
                                        let rows_clone = rows.clone();
                                        rsx! {
                                            div {
                                                key: "{row.id}",
                                                class: "cw-propgrid-row",
                                                span { class: "cw-text-xs cw-text-muted", "{row.label}" }
                                                {
                                                    match row.value {
                                                        PropFieldValue::Bool(flag) => rsx! {
                                                            ToggleSwitch {
                                                                small: true,
                                                                checked: flag,
                                                                on_toggle: move |next_b| {
                                                                    let mut next = rows_clone.clone();
                                                                    next[idx].value = PropFieldValue::Bool(next_b);
                                                                    on_change.call(next);
                                                                },
                                                            }
                                                        },
                                                        PropFieldValue::Number { value, min, max, step } => {
                                                            let num_str = format!("{value:.2}");
                                                            rsx! {
                                                                div {
                                                                    class: "cw-row",
                                                                    style: "gap:8px;",
                                                                    input {
                                                                        r#type: "range",
                                                                        style: "flex:1;accent-color:var(--cw-accent-primary);",
                                                                        min: "{min}",
                                                                        max: "{max}",
                                                                        step: "{step}",
                                                                        value: "{value}",
                                                                        oninput: move |e| {
                                                                            if let Ok(parsed) = e.value().parse::<f64>() {
                                                                                let mut next = rows_clone.clone();
                                                                                next[idx].value = PropFieldValue::Number {
                                                                                    value: parsed.clamp(min, max),
                                                                                    min,
                                                                                    max,
                                                                                    step,
                                                                                };
                                                                                on_change.call(next);
                                                                            }
                                                                        },
                                                                    }
                                                                    span { class: "cw-mono cw-text-xs cw-text-fg", "{num_str}" }
                                                                }
                                                            }
                                                        }
                                                        PropFieldValue::Text(txt) => rsx! {
                                                            input {
                                                                class: "cw-env-cell-input",
                                                                r#type: "text",
                                                                value: "{txt}",
                                                                oninput: move |e| {
                                                                    let mut next = rows_clone.clone();
                                                                    next[idx].value = PropFieldValue::Text(e.value());
                                                                    on_change.call(next);
                                                                },
                                                            }
                                                        },
                                                        PropFieldValue::Enum { value, options } => {
                                                            let opts_for_cb = options.clone();
                                                            rsx! {
                                                                select {
                                                                    class: "cw-env-cell-input",
                                                                    value: "{value}",
                                                                    onchange: move |e| {
                                                                        let mut next = rows_clone.clone();
                                                                        next[idx].value = PropFieldValue::Enum {
                                                                            value: e.value(),
                                                                            options: opts_for_cb.clone(),
                                                                        };
                                                                        on_change.call(next);
                                                                    },
                                                                    for opt in options {
                                                                        option { key: "{opt}", value: "{opt}", selected: opt == value, "{opt}" }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        PropFieldValue::ColorHex(hex) => rsx! {
                                                            div {
                                                                class: "cw-row",
                                                                style: "gap:6px;",
                                                                span {
                                                                    style: "width:16px;height:16px;border-radius:5px;background:{hex};border:1px solid rgba(255,255,255,0.25);flex-shrink:0;",
                                                                }
                                                                input {
                                                                    class: "cw-env-cell-input cw-mono",
                                                                    r#type: "text",
                                                                    value: "{hex}",
                                                                    oninput: move |e| {
                                                                        let mut next = rows_clone.clone();
                                                                        next[idx].value = PropFieldValue::ColorHex(e.value());
                                                                        on_change.call(next);
                                                                    },
                                                                }
                                                            }
                                                        },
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
            }
        }
    }
}
