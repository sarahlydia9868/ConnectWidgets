use dioxus::prelude::*;

use crate::inputs::{Button, ButtonVariant, ControlSize};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DevicePreset {
    Mobile,
    Tablet,
    Desktop,
}

impl DevicePreset {
    pub fn label(self) -> &'static str {
        match self {
            Self::Mobile => "Mobile",
            Self::Tablet => "Tablet",
            Self::Desktop => "Desktop",
        }
    }
}

/// Resolves `(width_px, height_px)` for fixed device presets, swapping axes in landscape.
/// Returns `None` for fluid `DevicePreset::Desktop`.
pub fn resolve_viewport_dimensions(preset: DevicePreset, landscape: bool) -> Option<(u32, u32)> {
    let base = match preset {
        DevicePreset::Mobile => (375, 420),
        DevicePreset::Tablet => (680, 380),
        DevicePreset::Desktop => return None,
    };
    if landscape {
        Some((base.1.max(base.0), base.0.min(base.1)))
    } else {
        Some(base)
    }
}

#[component]
pub fn ResponsiveViewportFrame(
    #[props(default = "Responsive Breakpoint Simulator".to_string())] title: String,
    #[props(default = DevicePreset::Mobile)] default_preset: DevicePreset,
    #[props(default)] class: String,
    children: Element,
) -> Element {
    let mut preset = use_signal(|| default_preset);
    let mut landscape = use_signal(|| false);
    let mut zoom_pct = use_signal(|| 100_u32);

    let cur_preset = preset();
    let is_land = landscape();
    let dims = resolve_viewport_dimensions(cur_preset, is_land);
    let dim_badge = match dims {
        Some((w, h)) => format!("{} · {w}×{h} px · {}%", cur_preset.label(), zoom_pct()),
        None => format!("Desktop · 100% Fluid · {}%", zoom_pct()),
    };
    let scale = (zoom_pct() as f64) / 100.0;
    let bezel_style = match dims {
        Some((w, h)) => {
            format!("width:{w}px;min-height:{h}px;max-width:100%;transform:scale({scale:.2});transform-origin:top center;")
        }
        None => {
            format!("width:100%;min-height:220px;transform:scale({scale:.2});transform-origin:top center;")
        }
    };
    let orient_lbl = if is_land { "Landscape" } else { "Portrait" };

    let presets = [
        DevicePreset::Mobile,
        DevicePreset::Tablet,
        DevicePreset::Desktop,
    ];

    rsx! {
        div {
            class: "cw-vp-shell {class}",
            role: "region",
            "aria-label": "{title}",
            div {
                class: "cw-row-between cw-row-wrap",
                div {
                    class: "cw-row",
                    style: "gap:8px;",
                    span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "{title}" }
                    span { class: "cw-mono cw-text-xs cw-text-muted", "{dim_badge}" }
                }
                div {
                    class: "cw-row-wrap",
                    style: "gap:6px;",
                    for p in presets {
                        Button {
                            key: "{p.label()}",
                            size: ControlSize::Sm,
                            variant: if cur_preset == p { ButtonVariant::Accent } else { ButtonVariant::Subtle },
                            onclick: move |_| preset.set(p),
                            "{p.label()}"
                        }
                    }
                    if cur_preset != DevicePreset::Desktop {
                        Button {
                            size: ControlSize::Sm,
                            variant: ButtonVariant::Standard,
                            onclick: move |_| landscape.set(!landscape()),
                            "↻ {orient_lbl}"
                        }
                    }
                    Button {
                        size: ControlSize::Sm,
                        variant: ButtonVariant::Subtle,
                        onclick: move |_| {
                            let next = if zoom_pct() == 100 { 85 } else { 100 };
                            zoom_pct.set(next);
                        },
                        "Zoom {zoom_pct}%"
                    }
                }
            }
            div {
                class: "cw-vp-canvas",
                div {
                    class: "cw-vp-bezel",
                    style: "{bezel_style}",
                    {children}
                }
            }
        }
    }
}

#[component]
pub fn AspectRatioBox(
    #[props(default = 1.7778)] ratio: f64,
    #[props(default)] class: String,
    #[props(default)] style: String,
    children: Element,
) -> Element {
    let clamped = ratio.clamp(0.2, 8.0);
    let box_style = format!(
        "aspect-ratio:{clamped:.4};width:100%;position:relative;overflow:hidden;border-radius:16px;{style}"
    );
    rsx! {
        div {
            class: "cw-card {class}",
            style: "{box_style}",
            {children}
        }
    }
}
