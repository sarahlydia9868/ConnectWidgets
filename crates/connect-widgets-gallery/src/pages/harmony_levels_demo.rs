use connect_widgets::{
    use_connect_theme, ColorHarmonyStrip, HarmonyRule, LevelsHistogram, LevelsParams,
};
use dioxus::prelude::*;

use crate::sample_card::ControlSampleCard;

#[component]
pub fn HarmonyAndLevelsDemoSection() -> Element {
    let mut theme = use_connect_theme();
    let mut levels = use_signal(LevelsParams::default);
    let seed = theme.accent_hex.read().clone();

    let bins: Vec<f32> = (0..48)
        .map(|i| {
            let x = (i as f32) / 47.0;
            let shadow_peak = (-((x - 0.26) * 6.5).powi(2)).exp() * 0.72;
            let highlight_peak = (-((x - 0.68) * 5.0).powi(2)).exp() * 0.92;
            (0.08 + shadow_peak + highlight_peak).clamp(0.05, 0.98)
        })
        .collect();

    rsx! {
        ControlSampleCard {
            full_span: true,
            title: "LevelsHistogram & ColorHarmonyStrip (Tonal Curve & Palette Synthesis)".to_string(),
            description: "Drag Black, Midtone Gamma, and White stops under the SVG luminance histogram, or click any synthesized harmony swatch to update the live app accent.".to_string(),
            code: "LevelsHistogram { bins, value: levels(), on_change: Some(EventHandler::new(move |l| levels.set(l))) }\nColorHarmonyStrip { seed_hex: accent(), default_rule: HarmonyRule::Triadic, on_pick_hex: Some(EventHandler::new(apply_hex)) }".to_string(),
            div {
                class: "cw-grid-2 cw-w-full",
                LevelsHistogram {
                    bins,
                    value: levels(),
                    on_change: Some(EventHandler::new(move |next| levels.set(next))),
                }
                ColorHarmonyStrip {
                    seed_hex: seed,
                    default_rule: HarmonyRule::Analogous,
                    on_pick_hex: Some(EventHandler::new(move |hex| theme.set_custom_accent(hex))),
                }
            }
        }
    }
}
