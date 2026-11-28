use dioxus::prelude::*;

use super::backdrop_model::{BackdropSettings, BackdropStyle, MouseEffect};
use super::provider::use_connect_theme;
use crate::icons::{Icon, IconName};
use crate::inputs::ToggleSwitch;

#[component]
pub fn BackdropPanel() -> Element {
    let mut theme = use_connect_theme();
    let b = *theme.backdrop.read();
    let all_off = !b.ambient_enabled && b.style == BackdropStyle::None && !b.mouse_reactive;

    rsx! {
        div {
            class: "cw-card cw-stack-md",
            style: "border-radius:18px;padding:16px 18px;",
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
                class: "cw-preset-grid",
                for preset in BackdropStyle::ALL {
                    button {
                        key: "{preset.as_id()}",
                        r#type: "button",
                        aria_pressed: "{b.style == preset}",
                        class: if b.style == preset {
                            "cw-btn-accent cw-text-xs"
                        } else {
                            "cw-btn-standard cw-text-xs"
                        },
                        style: "height:29px;padding:0 11px;border-radius:9px;font-weight:600;cursor:pointer;",
                        onclick: move |_| theme.backdrop.write().style = preset,
                        "{preset.label()}"
                    }
                }
            }

            div {
                class: "cw-stack-xs",
                style: if !b.mouse_reactive { "opacity:0.62;" } else { "" },
                span { class: "cw-text-xs cw-text-muted", style: "font-weight:600;", "Mouse Hover" }
                div {
                    class: "cw-preset-grid",
                    for fx in MouseEffect::ALL {
                        button {
                            key: "{fx.as_id()}",
                            r#type: "button",
                            aria_pressed: "{b.mouse_reactive && b.mouse_effect == fx}",
                            class: if b.mouse_reactive && b.mouse_effect == fx {
                                "cw-btn-accent cw-text-xs"
                            } else {
                                "cw-btn-standard cw-text-xs"
                            },
                            style: "height:28px;padding:0 11px;border-radius:9px;font-weight:600;cursor:pointer;",
                            onclick: move |_| {
                                let mut bd = theme.backdrop.write();
                                bd.mouse_reactive = true;
                                bd.mouse_effect = fx;
                            },
                            "{fx.label()}"
                        }
                    }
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
