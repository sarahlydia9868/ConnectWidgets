use dioxus::prelude::*;

use super::provider::use_connect_theme;
use crate::icons::{Icon, IconName};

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

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct GlassMaterialSettings {
    /// Surface opacity percentage (`25..=92`). Lower = more see-through liquid glass.
    pub opacity_pct: f64,
    /// Backdrop blur radius in pixels (`6..=44`).
    pub blur_px: f64,
    /// Corner roundness multiplier (`0.5..=1.5`).
    pub radius_scale: f64,
    pub density: UiDensity,
}

impl Default for GlassMaterialSettings {
    fn default() -> Self {
        Self {
            opacity_pct: 54.0,
            blur_px: 26.0,
            radius_scale: 1.0,
            density: UiDensity::Comfortable,
        }
    }
}

impl GlassMaterialSettings {
    pub fn to_inline_css_vars(self) -> String {
        let base = (self.opacity_pct / 100.0).clamp(0.22, 0.94);
        let win_top = (base * 0.92).clamp(0.20, 0.92);
        let win_bot = (base * 1.12).clamp(0.26, 0.96);
        let fly_top = (base * 0.98).clamp(0.24, 0.94);
        let fly_bot = (base * 1.16).clamp(0.30, 0.97);
        let blur = self.blur_px.clamp(4.0, 48.0);
        let rs = self.radius_scale.clamp(0.4, 1.6);
        format!(
            "--cw-glass-alpha-panel:{base:.2};\
             --cw-glass-alpha-window-top:{win_top:.2};\
             --cw-glass-alpha-window-bottom:{win_bot:.2};\
             --cw-glass-alpha-flyout-top:{fly_top:.2};\
             --cw-glass-alpha-flyout-bottom:{fly_bot:.2};\
             --cw-glass-blur:{blur:.0}px;\
             --cw-radius-sm:{:.0}px;--cw-radius-md:{:.0}px;--cw-radius-lg:{:.0}px;--cw-radius-xl:{:.0}px;",
            8.0 * rs,
            12.0 * rs,
            18.0 * rs,
            24.0 * rs
        )
    }
}

#[component]
pub fn GlassCustomizerPanel() -> Element {
    let mut theme = use_connect_theme();
    let gs = *theme.glass.read();

    rsx! {
        div {
            class: "cw-card cw-stack-sm",
            style: "border-radius:18px;padding:16px 18px;",
            div {
                class: "cw-row-between",
                div {
                    span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "Liquid Glass Material & Density" }
                    p { class: "cw-text-xs cw-text-muted", "Adjust window, toast, and flyout translucency, blur depth, corner roundness, and UI density." }
                }
                button {
                    r#type: "button",
                    class: "cw-btn-subtle cw-row cw-text-xs cw-text-accent",
                    style: "padding:4px 9px;border-radius:8px;font-weight:600;cursor:pointer;gap:4px;",
                    onclick: move |_| theme.glass.set(GlassMaterialSettings::default()),
                    Icon { name: IconName::RotateCcw, size: 12 }
                    span { "Reset Glass" }
                }
            }

            div {
                class: "cw-grid-3",
                div {
                    class: "cw-stack-xs",
                    div {
                        class: "cw-row-between cw-text-xs",
                        span { class: "cw-text-muted", style: "font-weight:600;", "Glass Opacity (See-Through)" }
                        span { class: "cw-mono cw-text-accent", "{gs.opacity_pct:.0}%" }
                    }
                    input {
                        r#type: "range",
                        min: "25",
                        max: "92",
                        step: "1",
                        aria_label: "Glass opacity percent",
                        value: "{gs.opacity_pct:.0}",
                        class: "cw-range",
                        oninput: move |evt| {
                            if let Ok(v) = evt.value().parse::<f64>() {
                                theme.glass.write().opacity_pct = v.clamp(25.0, 92.0);
                            }
                        },
                    }
                }

                div {
                    class: "cw-stack-xs",
                    div {
                        class: "cw-row-between cw-text-xs",
                        span { class: "cw-text-muted", style: "font-weight:600;", "Backdrop Blur" }
                        span { class: "cw-mono cw-text-accent", "{gs.blur_px:.0}px" }
                    }
                    input {
                        r#type: "range",
                        min: "6",
                        max: "44",
                        step: "1",
                        aria_label: "Backdrop blur radius",
                        value: "{gs.blur_px:.0}",
                        class: "cw-range",
                        oninput: move |evt| {
                            if let Ok(v) = evt.value().parse::<f64>() {
                                theme.glass.write().blur_px = v.clamp(6.0, 44.0);
                            }
                        },
                    }
                }

                div {
                    class: "cw-stack-xs",
                    div {
                        class: "cw-row-between cw-text-xs",
                        span { class: "cw-text-muted", style: "font-weight:600;", "UI Density" }
                        span { class: "cw-mono cw-text-accent", "{gs.density.as_str()}" }
                    }
                    div {
                        class: "cw-row",
                        style: "gap:6px;",
                        for (d, lbl) in [(UiDensity::Comfortable, "Comfortable"), (UiDensity::Compact, "Compact")] {
                            button {
                                key: "{lbl}",
                                r#type: "button",
                                class: if gs.density == d {
                                    "cw-btn-accent cw-text-xs cw-flex-1"
                                } else {
                                    "cw-btn-standard cw-text-xs cw-flex-1"
                                },
                                style: "height:28px;border-radius:8px;font-weight:600;cursor:pointer;",
                                onclick: move |_| theme.glass.write().density = d,
                                "{lbl}"
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn GlassCustomizerPopover() -> Element {
    let mut open = use_signal(|| false);
    let mut theme = use_connect_theme();
    let gs = *theme.glass.read();

    rsx! {
        div {
            class: "cw-anchor-wrap",
            button {
                r#type: "button",
                title: "Tune Liquid Glass Translucency & Blur",
                aria_label: "Glass material settings",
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
                    style: "width:265px;padding:14px;gap:10px;",
                    div {
                        class: "cw-row-between",
                        span { class: "cw-text-xs cw-text-fg", style: "font-weight:700;", "Liquid Glass Tuner" }
                        span { class: "cw-mono cw-text-xs cw-text-accent", "{gs.opacity_pct:.0}% · {gs.blur_px:.0}px" }
                    }
                    div {
                        class: "cw-stack-xs",
                        span { class: "cw-text-xs cw-text-muted", "Translucency (Lower = More See-Through)" }
                        input {
                            r#type: "range",
                            min: "25",
                            max: "92",
                            value: "{gs.opacity_pct:.0}",
                            aria_label: "Quick glass opacity",
                            class: "cw-range",
                            oninput: move |evt| {
                                if let Ok(v) = evt.value().parse::<f64>() {
                                    theme.glass.write().opacity_pct = v.clamp(25.0, 92.0);
                                }
                            },
                        }
                    }
                    div {
                        class: "cw-stack-xs",
                        span { class: "cw-text-xs cw-text-muted", "Backdrop Blur ({gs.blur_px:.0}px)" }
                        input {
                            r#type: "range",
                            min: "6",
                            max: "44",
                            value: "{gs.blur_px:.0}",
                            aria_label: "Quick glass blur",
                            class: "cw-range",
                            oninput: move |evt| {
                                if let Ok(v) = evt.value().parse::<f64>() {
                                    theme.glass.write().blur_px = v.clamp(6.0, 44.0);
                                }
                            },
                        }
                    }
                }
            }
        }
    }
}
