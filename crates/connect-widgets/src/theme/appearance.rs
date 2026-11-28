use dioxus::prelude::*;

use super::backdrop_model::{BackdropStyle, MouseEffect};
use super::provider::use_connect_theme;
use super::theme_presets::{apply_theme_profile, THEME_PROFILES};
use crate::icons::{Icon, IconName};
use crate::inputs::ToggleSwitch;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum UiDensity {
    #[default]
    Comfortable,
    Compact,
}

impl UiDensity {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Comfortable => "comfortable",
            Self::Compact => "compact",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ViewTransition {
    #[default]
    Glide,
    Float,
    Drift,
    Cascade,
    Fade,
}

impl ViewTransition {
    pub const ALL: [Self; 5] = [
        Self::Glide,
        Self::Float,
        Self::Drift,
        Self::Cascade,
        Self::Fade,
    ];

    pub const fn as_id(self) -> &'static str {
        match self {
            Self::Glide => "glide",
            Self::Float => "float",
            Self::Drift => "drift",
            Self::Cascade => "cascade",
            Self::Fade => "fade",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Glide => "Glide",
            Self::Float => "Float",
            Self::Drift => "Drift",
            Self::Cascade => "Cascade",
            Self::Fade => "Fade",
        }
    }

    pub fn from_id(id: &str) -> Self {
        match id.trim() {
            "glide" | "slide" | "spring" => Self::Glide,
            "float" | "scale" | "zoom" => Self::Float,
            "drift" | "flip" => Self::Drift,
            "cascade" | "stagger" => Self::Cascade,
            "fade" => Self::Fade,
            _ => Self::Glide,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SurfaceSettings {
    /// Surface opacity percentage (`25..=92`).
    pub opacity_pct: f64,
    /// Backdrop blur radius in pixels (`6..=44`).
    pub blur_px: f64,
    /// Corner roundness multiplier (`0.5..=1.5`).
    pub radius_scale: f64,
    pub density: UiDensity,
    pub transition: ViewTransition,
}

impl Default for SurfaceSettings {
    fn default() -> Self {
        Self {
            opacity_pct: 54.0,
            blur_px: 26.0,
            radius_scale: 1.0,
            density: UiDensity::Comfortable,
            transition: ViewTransition::Glide,
        }
    }
}

impl SurfaceSettings {
    pub fn to_inline_css_vars(self) -> String {
        let base = (self.opacity_pct / 100.0).clamp(0.22, 0.94);
        let win_top = (base * 0.92).clamp(0.20, 0.92);
        let win_bot = (base * 1.12).clamp(0.26, 0.96);
        let fly_top = win_top;
        let fly_bot = win_bot;
        let blur = self.blur_px.clamp(4.0, 48.0);
        let rs = self.radius_scale.clamp(0.4, 1.6);
        format!(
            "--cw-surface-alpha-panel:{base:.2};\
             --cw-surface-alpha-window-top:{win_top:.2};\
             --cw-surface-alpha-window-bottom:{win_bot:.2};\
             --cw-surface-alpha-flyout-top:{fly_top:.2};\
             --cw-surface-alpha-flyout-bottom:{fly_bot:.2};\
             --cw-surface-blur:{blur:.0}px;\
             --cw-radius-sm:{:.0}px;--cw-radius-md:{:.0}px;--cw-radius-lg:{:.0}px;--cw-radius-xl:{:.0}px;",
            8.0 * rs,
            12.0 * rs,
            18.0 * rs,
            24.0 * rs
        )
    }
}

#[component]
pub fn AppearancePanel() -> Element {
    let mut theme = use_connect_theme();
    let s = *theme.surface.read();

    rsx! {
        div {
            class: "cw-card cw-stack-sm",
            style: "border-radius:18px;padding:16px 18px;",
            div {
                class: "cw-row-between",
                span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "Appearance & Density" }
                button {
                    r#type: "button",
                    class: "cw-btn-subtle cw-row cw-text-xs cw-text-accent",
                    style: "padding:4px 9px;border-radius:8px;font-weight:600;cursor:pointer;gap:4px;",
                    onclick: move |_| theme.surface.set(SurfaceSettings::default()),
                    Icon { name: IconName::RotateCcw, size: 12 }
                    span { "Reset" }
                }
            }

            div {
                class: "cw-grid-2",
                div {
                    class: "cw-stack-xs",
                    div {
                        class: "cw-row-between cw-text-xs",
                        span { class: "cw-text-muted", style: "font-weight:600;", "Surface Opacity" }
                        span { class: "cw-mono cw-text-accent", "{s.opacity_pct:.0}%" }
                    }
                    input {
                        r#type: "range",
                        min: "25",
                        max: "92",
                        step: "1",
                        aria_label: "Surface opacity percent",
                        value: "{s.opacity_pct:.0}",
                        class: "cw-range",
                        oninput: move |evt| {
                            if let Ok(v) = evt.value().parse::<f64>() {
                                theme.surface.write().opacity_pct = v.clamp(25.0, 92.0);
                            }
                        },
                    }
                }

                div {
                    class: "cw-stack-xs",
                    div {
                        class: "cw-row-between cw-text-xs",
                        span { class: "cw-text-muted", style: "font-weight:600;", "Backdrop Blur" }
                        span { class: "cw-mono cw-text-accent", "{s.blur_px:.0}px" }
                    }
                    input {
                        r#type: "range",
                        min: "6",
                        max: "44",
                        step: "1",
                        aria_label: "Backdrop blur radius",
                        value: "{s.blur_px:.0}",
                        class: "cw-range",
                        oninput: move |evt| {
                            if let Ok(v) = evt.value().parse::<f64>() {
                                theme.surface.write().blur_px = v.clamp(6.0, 44.0);
                            }
                        },
                    }
                }

                div {
                    class: "cw-stack-xs",
                    div {
                        class: "cw-row-between cw-text-xs",
                        span { class: "cw-text-muted", style: "font-weight:600;", "Corner Radius" }
                        span { class: "cw-mono cw-text-accent", "{(s.radius_scale * 100.0):.0}%" }
                    }
                    input {
                        r#type: "range",
                        min: "50",
                        max: "150",
                        step: "5",
                        aria_label: "Corner radius scale percent",
                        value: "{(s.radius_scale * 100.0):.0}",
                        class: "cw-range",
                        oninput: move |evt| {
                            if let Ok(v) = evt.value().parse::<f64>() {
                                theme.surface.write().radius_scale = (v / 100.0).clamp(0.5, 1.5);
                            }
                        },
                    }
                }

                div {
                    class: "cw-stack-xs",
                    div {
                        class: "cw-row-between cw-text-xs",
                        span { class: "cw-text-muted", style: "font-weight:600;", "UI Density" }
                        span { class: "cw-mono cw-text-accent", "{s.density.as_str()}" }
                    }
                    div {
                        class: "cw-row",
                        style: "gap:6px;",
                        for (d, lbl) in [(UiDensity::Comfortable, "Comfortable"), (UiDensity::Compact, "Compact")] {
                            button {
                                key: "{lbl}",
                                r#type: "button",
                                class: if s.density == d {
                                    "cw-btn-accent cw-text-xs cw-flex-1"
                                } else {
                                    "cw-btn-standard cw-text-xs cw-flex-1"
                                },
                                style: "height:28px;border-radius:8px;font-weight:600;cursor:pointer;",
                                onclick: move |_| theme.surface.write().density = d,
                                "{lbl}"
                            }
                        }
                    }
                }
            }

            div {
                class: "cw-stack-xs",
                style: "padding-top:4px;",
                span { class: "cw-text-xs cw-text-muted", style: "font-weight:600;", "Theme Presets" }
                div {
                    class: "cw-preset-grid",
                    for p in THEME_PROFILES {
                        button {
                            key: "{p.id}",
                            r#type: "button",
                            class: "cw-btn-standard cw-row cw-text-xs",
                            style: "height:28px;padding:0 11px;border-radius:9px;font-weight:600;cursor:pointer;gap:6px;",
                            onclick: move |_| apply_theme_profile(&mut theme, &p),
                            span {
                                style: "width:8px;height:8px;border-radius:999px;background:{p.accent_hex};flex-shrink:0;",
                            }
                            span { "{p.label}" }
                        }
                    }
                }
            }

            div {
                class: "cw-stack-xs",
                style: "padding-top:4px;",
                span { class: "cw-text-xs cw-text-muted", style: "font-weight:600;", "View & Tab Transition" }
                div {
                    class: "cw-preset-grid",
                    for tr in ViewTransition::ALL {
                        button {
                            key: "{tr.as_id()}",
                            r#type: "button",
                            aria_pressed: "{s.transition == tr}",
                            class: if s.transition == tr {
                                "cw-btn-accent cw-text-xs"
                            } else {
                                "cw-btn-standard cw-text-xs"
                            },
                            style: "height:28px;padding:0 12px;border-radius:9px;font-weight:600;cursor:pointer;",
                            onclick: move |_| theme.surface.write().transition = tr,
                            "{tr.label()}"
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn AppearancePopover() -> Element {
    let mut open = use_signal(|| false);
    let mut theme = use_connect_theme();
    let s = *theme.surface.read();
    let b = *theme.backdrop.read();

    rsx! {
        div {
            class: "cw-anchor-wrap",
            button {
                r#type: "button",
                title: "Appearance settings",
                aria_label: "Appearance settings",
                aria_expanded: "{open()}",
                class: "cw-icon-btn cw-icon-btn-sm cw-btn-standard",
                onclick: move |_| open.set(!open()),
                Icon { name: IconName::Sliders, size: 15 }
            }
            if open() {
                div {
                    class: "cw-backdrop-dismiss",
                    onclick: move |_| open.set(false),
                }
                div {
                    class: "cw-flyout cw-dropdown-panel cw-anim-flyout",
                    "data-align": "end",
                    style: "width:276px;padding:14px;gap:11px;",
                    div {
                        class: "cw-row-between",
                        span { class: "cw-text-xs cw-text-fg", style: "font-weight:700;", "Appearance" }
                        span { class: "cw-mono cw-text-xs cw-text-accent", "{s.opacity_pct:.0}% · {s.blur_px:.0}px" }
                    }
                    div {
                        class: "cw-stack-xs",
                        span { class: "cw-text-xs cw-text-muted", "Opacity" }
                        input {
                            r#type: "range",
                            min: "25",
                            max: "92",
                            value: "{s.opacity_pct:.0}",
                            aria_label: "Quick surface opacity",
                            class: "cw-range",
                            oninput: move |evt| {
                                if let Ok(v) = evt.value().parse::<f64>() {
                                    theme.surface.write().opacity_pct = v.clamp(25.0, 92.0);
                                }
                            },
                        }
                    }
                    div {
                        class: "cw-stack-xs",
                        span { class: "cw-text-xs cw-text-muted", "Blur ({s.blur_px:.0}px)" }
                        input {
                            r#type: "range",
                            min: "6",
                            max: "44",
                            value: "{s.blur_px:.0}",
                            aria_label: "Quick backdrop blur",
                            class: "cw-range",
                            oninput: move |evt| {
                                if let Ok(v) = evt.value().parse::<f64>() {
                                    theme.surface.write().blur_px = v.clamp(6.0, 44.0);
                                }
                            },
                        }
                    }
                    div {
                        class: "cw-stack-xs",
                        style: "padding-top:6px;border-top:1px solid var(--cw-border);",
                        div {
                            class: "cw-row-between cw-text-xs",
                            span { class: "cw-text-muted", "Background" }
                            ToggleSwitch {
                                small: true,
                                checked: b.ambient_enabled,
                                on_label: Some("Ambient".to_string()),
                                off_label: Some("Ambient".to_string()),
                                aria_label: Some("Ambient background layer".to_string()),
                                on_toggle: move |next| theme.backdrop.write().ambient_enabled = next,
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
                                    style: "height:25px;padding:0 8px;border-radius:7px;font-size:11px;font-weight:600;cursor:pointer;",
                                    onclick: move |_| theme.backdrop.write().style = preset,
                                    "{preset.label()}"
                                }
                            }
                        }
                        div {
                            class: "cw-row-between cw-text-xs",
                            style: "padding-top:4px;",
                            span { class: "cw-text-muted", "Mouse Hover" }
                            ToggleSwitch {
                                small: true,
                                checked: b.mouse_reactive,
                                on_label: Some("On".to_string()),
                                off_label: Some("Off".to_string()),
                                aria_label: Some("Mouse hover effects".to_string()),
                                on_toggle: move |next| theme.backdrop.write().mouse_reactive = next,
                            }
                        }
                        div {
                            class: "cw-preset-grid",
                            style: if !b.mouse_reactive { "opacity:0.62;" } else { "" },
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
                                    style: "height:25px;padding:0 8px;border-radius:7px;font-size:11px;font-weight:600;cursor:pointer;",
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
                }
            }
        }
    }
}
