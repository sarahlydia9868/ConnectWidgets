use dioxus::prelude::*;

use super::backdrop_model::{BackdropSettings, BackdropStyle, MouseEffect};
use super::provider::use_connect_theme;
use crate::icons::{Icon, IconName};
use crate::inputs::{ComboBox, SelectOption, ToggleSwitch};

#[component]
pub fn BackdropPanel() -> Element {
    let mut theme = use_connect_theme();
    let b = *theme.backdrop.read();
    let all_off = !b.ambient_enabled && b.style == BackdropStyle::None && !b.mouse_reactive;

    let style_options: Vec<SelectOption> = BackdropStyle::ALL
        .iter()
        .map(|preset| SelectOption::new(preset.as_id(), preset.label()))
        .collect();
    let effect_options: Vec<SelectOption> = MouseEffect::ALL
        .iter()
        .map(|fx| SelectOption::new(fx.as_id(), fx.label()))
        .collect();

    rsx! {
        div {
            class: "cw-card cw-stack-md",
            style: "border-radius:var(--cw-radius-lg, 16px);padding:16px 18px;",
            div {
                class: "cw-row-between",
                span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "Animated Background" }
                div {
                    class: "cw-row",
                    style: "gap:14px;flex-wrap:wrap;",
                    ToggleSwitch {
                        small: true,
                        checked: b.ambient_enabled,
                        on_label: Some("Ambient".to_string()),
                        off_label: Some("Ambient".to_string()),
                        aria_label: Some("Ambient background layer".to_string()),
                        on_toggle: move |next| theme.backdrop.write().ambient_enabled = next,
                    }
                    ToggleSwitch {
                        small: true,
                        checked: b.mouse_reactive,
                        on_label: Some("Mouse".to_string()),
                        off_label: Some("Mouse".to_string()),
                        aria_label: Some("Mouse reactive background".to_string()),
                        on_toggle: move |next| theme.backdrop.write().mouse_reactive = next,
                    }
                    ToggleSwitch {
                        small: true,
                        checked: b.pause_on_blur,
                        on_label: Some("Eco".to_string()),
                        off_label: Some("Eco".to_string()),
                        aria_label: Some("Pause background on window blur".to_string()),
                        on_toggle: move |next| theme.backdrop.write().pause_on_blur = next,
                    }
                    button {
                        r#type: "button",
                        class: "cw-btn-subtle cw-row cw-text-xs cw-text-accent",
                        style: "padding:4px 9px;border-radius:8px;font-weight:600;cursor:pointer;gap:4px;",
                        onclick: move |_| theme.backdrop.set(BackdropSettings::default()),
                        Icon { name: IconName::RotateCcw, size: 12 }
                        span { "Reset" }
                    }
                }
            }

            div {
                class: "cw-grid-2",
                ComboBox {
                    label: Some("Background Style".to_string()),
                    options: style_options,
                    value: b.style.as_id().to_string(),
                    on_change: move |id: String| {
                        theme.backdrop.write().style = BackdropStyle::from_id(&id);
                    },
                }
                ComboBox {
                    label: Some("Mouse Hover".to_string()),
                    options: effect_options,
                    value: b.mouse_effect.as_id().to_string(),
                    disabled: !b.mouse_reactive,
                    on_change: move |id: String| {
                        let mut bd = theme.backdrop.write();
                        bd.mouse_reactive = true;
                        bd.mouse_effect = MouseEffect::from_id(&id);
                    },
                }
            }

            div {
                class: "cw-grid-2",
                style: if all_off { "opacity:0.45;pointer-events:none;" } else { "" },
                div {
                    class: "cw-stack-xs",
                    div {
                        class: "cw-row-between cw-text-xs",
                        span { class: "cw-text-muted", style: "font-weight:600;", "Intensity" }
                        span { class: "cw-mono cw-text-accent", "{b.intensity_pct:.0}%" }
                    }
                    input {
                        r#type: "range",
                        min: "10",
                        max: "100",
                        step: "1",
                        disabled: all_off,
                        aria_label: "Background intensity percent",
                        value: "{b.intensity_pct:.0}",
                        class: "cw-range",
                        oninput: move |evt| {
                            if let Ok(v) = evt.value().parse::<f64>() {
                                theme.backdrop.write().intensity_pct = v.clamp(10.0, 100.0);
                            }
                        },
                    }
                }

                div {
                    class: "cw-stack-xs",
                    div {
                        class: "cw-row-between cw-text-xs",
                        span { class: "cw-text-muted", style: "font-weight:600;", "Speed" }
                        span { class: "cw-mono cw-text-accent", "{b.speed_pct:.0}%" }
                    }
                    input {
                        r#type: "range",
                        min: "20",
                        max: "200",
                        step: "5",
                        disabled: all_off,
                        aria_label: "Background animation speed percent",
                        value: "{b.speed_pct:.0}",
                        class: "cw-range",
                        oninput: move |evt| {
                            if let Ok(v) = evt.value().parse::<f64>() {
                                theme.backdrop.write().speed_pct = v.clamp(20.0, 200.0);
                            }
                        },
                    }
                }
            }
        }
    }
}
