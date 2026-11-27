use dioxus::prelude::*;

use crate::icons::{Icon, IconName};
use crate::theme::{is_light_hex, ACCENT_PRESETS, DEFAULT_ACCENT_HEX};

#[component]
pub fn Slider(
    #[props(default)] label: Option<String>,
    #[props(default)] value_label: Option<String>,
    #[props(default = 0.0)] min: f64,
    #[props(default = 100.0)] max: f64,
    #[props(default = 1.0)] step: f64,
    value: f64,
    on_change: EventHandler<f64>,
    #[props(default = false)] disabled: bool,
) -> Element {
    let span = (max - min).abs().max(1e-6);
    let fill_pct = (((value - min) / span) * 100.0).clamp(0.0, 100.0);
    let track_style = format!(
        "background:linear-gradient(90deg, var(--cw-accent-primary) {fill_pct:.1}%, var(--cw-border-strong) {fill_pct:.1}%);"
    );

    rsx! {
        div {
            class: "cw-stack-xs cw-w-full",
            if label.is_some() || value_label.is_some() {
                div {
                    class: "cw-row-between cw-text-xs",
                    if let Some(lbl) = &label {
                        span {
                            class: "cw-text-muted",
                            style: "font-weight: 600;",
                            "{lbl}"
                        }
                    }
                    if let Some(val_lbl) = &value_label {
                        span {
                            class: "cw-mono cw-text-accent cw-tabular",
                            style: "font-weight: 700;",
                            "{val_lbl}"
                        }
                    }
                }
            }
            input {
                r#type: "range",
                min: "{min}",
                max: "{max}",
                step: "{step}",
                value: "{value}",
                disabled: disabled,
                aria_label: label.unwrap_or_else(|| "Range slider".to_string()),
                class: "cw-range",
                style: "{track_style}",
                oninput: move |evt| {
                    if let Ok(parsed) = evt.value().parse::<f64>() {
                        on_change.call(parsed);
                    }
                },
            }
        }
    }
}

#[component]
pub fn RatingControl(
    #[props(default)] label: Option<String>,
    value: u8,
    #[props(default = 5)] max: u8,
    on_change: EventHandler<u8>,
    #[props(default = false)] read_only: bool,
) -> Element {
    let mut hovered: Signal<Option<u8>> = use_signal(|| None);
    let display = hovered().unwrap_or(value);

    rsx! {
        div {
            class: "cw-stack-xs",
            if let Some(lbl) = label {
                div { class: "cw-field-label", "{lbl}" }
            }
            div {
                role: "radiogroup",
                class: "cw-row",
                style: "gap: 4px;",
                onmouseleave: move |_| hovered.set(None),
                for idx in 1..=max {
                    {
                        let filled = idx <= display;
                        let star_cls = if filled {
                            "cw-star-filled"
                        } else {
                            "cw-text-subtle"
                        };
                        rsx! {
                            button {
                                key: "{idx}",
                                r#type: "button",
                                disabled: read_only,
                                aria_label: "Rate {idx} of {max}",
                                style: if filled {
                                    "padding:2px;color:#fbbf24;cursor:pointer;transition:transform 0.15s ease;"
                                } else {
                                    "padding:2px;cursor:pointer;transition:transform 0.15s ease;"
                                },
                                onmouseenter: move |_| {
                                    if !read_only {
                                        hovered.set(Some(idx));
                                    }
                                },
                                onclick: move |_| {
                                    if !read_only {
                                        on_change.call(idx);
                                    }
                                },
                                Icon { name: IconName::Star, size: 20, class: star_cls.to_string() }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ColorSwatch {
    pub hex: String,
    pub name: String,
}

#[component]
pub fn ColorSwatchPicker(
    label: String,
    value: String,
    on_change: EventHandler<String>,
    #[props(default)] presets: Option<Vec<ColorSwatch>>,
    #[props(default = DEFAULT_ACCENT_HEX.to_string())] default_color: String,
    #[props(default)] auto_accent: Option<bool>,
    #[props(default)] system_accent_hex: Option<String>,
    #[props(default)] on_toggle_auto_accent: Option<EventHandler<bool>>,
) -> Element {
    let swatches: Vec<ColorSwatch> = presets.unwrap_or_else(|| {
        ACCENT_PRESETS
            .iter()
            .map(|p| ColorSwatch {
                hex: p.hex.to_string(),
                name: p.name.to_string(),
            })
            .collect()
    });
    let norm = value.to_ascii_lowercase();
    let is_auto = auto_accent.unwrap_or(false);
    let is_default = !is_auto && norm == default_color.to_ascii_lowercase();
    let auto_title = match &system_accent_hex {
        Some(sys_hex) => format!(
            "Auto system accent (Windows / Android · {})",
            sys_hex.to_ascii_uppercase()
        ),
        None => "Auto system accent (Windows / Android)".to_string(),
    };

    rsx! {
        div {
            class: "cw-card cw-stack-md",
            style: "border-radius: 18px; padding: 16px 18px;",
            div {
                class: "cw-row-between",
                h4 {
                    class: "cw-text-sm cw-text-fg",
                    style: "font-weight: 700;",
                    "{label}"
                }
                div {
                    class: "cw-row-wrap",
                    style: "gap: 8px;",
                    if let Some(auto_cb) = on_toggle_auto_accent {
                        button {
                            r#type: "button",
                            title: "{auto_title}",
                            aria_pressed: "{is_auto}",
                            class: if is_auto {
                                "cw-btn-accent cw-row cw-text-xs"
                            } else {
                                "cw-btn-standard cw-row cw-text-xs"
                            },
                            style: "padding: 4px 10px; border-radius: 999px; cursor: pointer; font-weight: 700; gap: 5px;",
                            onclick: move |_| auto_cb.call(!is_auto),
                            Icon { name: IconName::Sparkles, size: 12 }
                            span { "Auto (System)" }
                        }
                    }
                    span {
                        class: "cw-mono cw-text-xs cw-text-muted",
                        style: "text-transform: uppercase;",
                        "{value}"
                    }
                    if !is_default && !is_auto {
                        button {
                            r#type: "button",
                            class: "cw-btn-subtle cw-row cw-text-xs cw-text-accent",
                            style: "padding: 3px 8px; border-radius: 8px; cursor: pointer; font-weight: 600; gap: 4px;",
                            onclick: move |_| on_change.call(default_color.clone()),
                            Icon { name: IconName::RotateCcw, size: 12 }
                            span { "Reset" }
                        }
                    }
                }
            }

            div {
                style: "display: grid; grid-template-columns: repeat(8, minmax(0, 1fr)); gap: 10px; justify-items: center;",
                for sw in swatches.iter() {
                    {
                        let active = !is_auto && norm == sw.hex.to_ascii_lowercase();
                        let light = is_light_hex(&sw.hex);
                        let sw_hex = sw.hex.clone();
                        let sw_name = sw.name.clone();
                        let ring_style = if active {
                            format!(
                                "width:30px;height:30px;border-radius:9999px;background:{sw_hex};\
                                 box-shadow:0 0 0 2px var(--cw-bg-app), 0 0 0 4px var(--cw-text-primary);\
                                 transform:scale(1.1);cursor:pointer;display:flex;align-items:center;justify-content:center;"
                            )
                        } else {
                            format!(
                                "width:30px;height:30px;border-radius:9999px;background:{sw_hex};\
                                 border:1px solid rgba(255,255,255,0.26);cursor:pointer;\
                                 display:flex;align-items:center;justify-content:center;transition:transform 0.15s ease;"
                            )
                        };
                        let check_color = if light { "color:#0f172a;" } else { "color:#ffffff;" };
                        rsx! {
                            button {
                                key: "{sw_hex}",
                                r#type: "button",
                                title: "{sw_name}",
                                aria_label: "{sw_name}",
                                style: "{ring_style}",
                                onclick: move |_| on_change.call(sw_hex.clone()),
                                if active {
                                    span {
                                        style: "{check_color}display:flex;",
                                        Icon { name: IconName::Check, size: 14 }
                                    }
                                }
                            }
                        }
                    }
                }

                label {
                    title: "Custom color",
                    style: "position:relative;width:30px;height:30px;border-radius:9999px;cursor:pointer;overflow:hidden;\
                            border:1px dashed var(--cw-border-strong);\
                            background:linear-gradient(135deg,var(--cw-accent-primary),#a855f7,#38bdf8);",
                    input {
                        r#type: "color",
                        aria_label: "Custom color",
                        value: "{norm}",
                        style: "position:absolute;inset:0;opacity:0;width:100%;height:100%;cursor:pointer;",
                        oninput: move |evt| on_change.call(evt.value()),
                    }
                }
            }
        }
    }
}
