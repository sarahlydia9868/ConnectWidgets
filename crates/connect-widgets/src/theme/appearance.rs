use std::rc::Rc;

use dioxus::prelude::*;

use super::backdrop_model::{BackdropStyle, MouseEffect};
use super::palette::ThemePreference;
use super::provider::use_connect_theme;
use crate::icons::{Icon, IconName};
use crate::inputs::{ColorSwatchPopover, ComboBox, SelectOption, ToggleSwitch};
use crate::overlays::AnchoredFlyout;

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
            }

            div {
                class: "cw-row-between",
                style: "padding-top:2px;",
                span { class: "cw-text-xs cw-text-muted", style: "font-weight:600;", "UI Density" }
                div {
                    class: "cw-row",
                    style: "gap:6px;",
                    for (d, lbl) in [(UiDensity::Comfortable, "Comfortable"), (UiDensity::Compact, "Compact")] {
                        button {
                            key: "{lbl}",
                            r#type: "button",
                            class: if s.density == d {
                                "cw-btn-accent cw-text-xs"
                            } else {
                                "cw-btn-standard cw-text-xs"
                            },
                            style: "height:28px;padding:0 12px;border-radius:8px;font-weight:600;cursor:pointer;",
                            onclick: move |_| theme.surface.write().density = d,
                            "{lbl}"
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
    let mut anchor_data: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let mut theme = use_connect_theme();
    let is_open = open();
    let b = *theme.backdrop.read();
    let cur_pref = *theme.mode_preference.read();
    let accent_hex = theme.accent_hex.read().clone();
    let is_auto_accent = *theme.auto_accent.read();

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
            class: if is_open { "cw-anchor-wrap cw-flyout-open" } else { "cw-anchor-wrap" },
            onmounted: move |evt| anchor_data.set(Some(evt.data())),
            onkeydown: move |evt| {
                if is_open && evt.key() == Key::Escape {
                    evt.prevent_default();
                    open.set(false);
                }
            },
            button {
                r#type: "button",
                title: "Appearance settings",
                aria_label: "Appearance settings",
                aria_expanded: "{is_open}",
                class: "cw-icon-btn cw-icon-btn-sm cw-btn-standard",
                onclick: move |_| open.set(!is_open),
                Icon { name: IconName::Sliders, size: 15 }
            }
            AnchoredFlyout {
                open: is_open,
                anchor: anchor_data,
                align_end: true,
                min_width: 280.0,
                estimated_height: 320.0,
                role: "dialog".to_string(),
                extra_style: "width:min(288px,calc(100vw - 24px));padding:14px;gap:12px;".to_string(),
                on_close: move |_| open.set(false),
                div {
                    class: "cw-row-between",
                    span { class: "cw-text-xs cw-text-fg", style: "font-weight:700;", "Appearance" }
                    div {
                        class: "cw-row",
                        style: "gap:4px;",
                        for (pref, lbl) in [
                            (ThemePreference::Dark, "Dark"),
                            (ThemePreference::Light, "Light"),
                            (ThemePreference::Auto, "Auto"),
                        ] {
                            button {
                                key: "{lbl}",
                                r#type: "button",
                                aria_pressed: "{cur_pref == pref}",
                                class: if cur_pref == pref {
                                    "cw-btn-accent cw-text-xs"
                                } else {
                                    "cw-btn-standard cw-text-xs"
                                },
                                style: "height:24px;padding:0 8px;border-radius:7px;font-size:11px;font-weight:600;cursor:pointer;",
                                onclick: move |_| theme.set_mode_preference(pref),
                                "{lbl}"
                            }
                        }
                    }
                }

                div {
                    class: "cw-stack-sm",
                    style: "padding-top:8px;border-top:1px solid var(--cw-border);",
                    div {
                        class: "cw-row-between cw-text-xs",
                        span { class: "cw-text-muted", style: "font-weight:600;", "Background" }
                        div {
                            class: "cw-row",
                            style: "gap:10px;",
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
                                aria_label: Some("Mouse hover effects".to_string()),
                                on_toggle: move |next| theme.backdrop.write().mouse_reactive = next,
                            }
                        }
                    }
                    ComboBox {
                        label: Some("Style".to_string()),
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
                    class: "cw-row-between",
                    style: "padding-top:8px;border-top:1px solid var(--cw-border);",
                    ToggleSwitch {
                        small: true,
                        checked: is_auto_accent,
                        on_label: Some("Auto Accent".to_string()),
                        off_label: Some("Auto Accent".to_string()),
                        aria_label: Some("Auto system accent".to_string()),
                        on_toggle: move |next| theme.set_auto_accent(next),
                    }
                    ColorSwatchPopover {
                        value_hex: accent_hex,
                        label: "Accent color".to_string(),
                        size_px: 26,
                        on_change: move |hex: String| theme.set_custom_accent(hex),
                    }
                }
            }
        }
    }
}
