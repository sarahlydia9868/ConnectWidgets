use dioxus::prelude::*;

use super::button::{Button, ButtonVariant, ControlSize};
use super::color_studio::HsvaColor;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum HarmonyRule {
    #[default]
    Analogous,
    Complementary,
    Triadic,
    SplitComplementary,
    Tetradic,
}

impl HarmonyRule {
    pub const ALL: [Self; 5] = [
        Self::Analogous,
        Self::Complementary,
        Self::Triadic,
        Self::SplitComplementary,
        Self::Tetradic,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Analogous => "Analogous",
            Self::Complementary => "Complementary",
            Self::Triadic => "Triadic",
            Self::SplitComplementary => "Split-Comp",
            Self::Tetradic => "Tetradic",
        }
    }

    pub const fn hue_offsets(self) -> &'static [f64] {
        match self {
            Self::Analogous => &[-32.0, -16.0, 0.0, 16.0, 32.0],
            Self::Complementary => &[0.0, 180.0],
            Self::Triadic => &[0.0, 120.0, 240.0],
            Self::SplitComplementary => &[0.0, 150.0, 210.0],
            Self::Tetradic => &[0.0, 90.0, 180.0, 270.0],
        }
    }
}

/// Computes harmonious HEX color swatches around `seed_hex` for the given `HarmonyRule`.
pub fn compute_harmony_swatches(seed_hex: &str, rule: HarmonyRule) -> Vec<String> {
    let base = HsvaColor::from_hex(seed_hex, 1.0);
    let safe_s = base.s.clamp(0.45, 0.92);
    let safe_v = base.v.clamp(0.55, 0.95);
    rule.hue_offsets()
        .iter()
        .map(|off| HsvaColor::new(base.h + *off, safe_s, safe_v, 1.0).to_hex())
        .collect()
}

#[component]
pub fn ColorHarmonyStrip(
    seed_hex: String,
    #[props(default)] default_rule: HarmonyRule,
    #[props(default)] on_pick_hex: Option<EventHandler<String>>,
) -> Element {
    let mut rule = use_signal(|| default_rule);
    let cur_rule = rule();
    let swatches = compute_harmony_swatches(&seed_hex, cur_rule);

    rsx! {
        div {
            class: "cw-harmony-card",
            div {
                class: "cw-row-between",
                style: "flex-wrap:wrap;gap:8px;",
                span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "Color Harmony Generator" }
                div {
                    class: "cw-row-wrap",
                    style: "gap:5px;",
                    for r in HarmonyRule::ALL {
                        Button {
                            key: "{r.label()}",
                            size: ControlSize::Sm,
                            variant: if cur_rule == r {
                                ButtonVariant::Accent
                            } else {
                                ButtonVariant::Standard
                            },
                            onclick: move |_| rule.set(r),
                            "{r.label()}"
                        }
                    }
                }
            }

            div {
                class: "cw-harmony-strip",
                for hex in swatches {
                    {
                        let h_click = hex.clone();
                        let upper = hex.to_ascii_uppercase();
                        rsx! {
                            button {
                                key: "{hex}",
                                r#type: "button",
                                title: "Apply {upper}",
                                aria_label: "Harmony swatch {upper}",
                                class: "cw-harmony-swatch",
                                style: "background:{hex};",
                                onclick: move |_| {
                                    if let Some(cb) = &on_pick_hex {
                                        cb.call(h_click.clone());
                                    }
                                },
                                span {
                                    class: "cw-harmony-chip cw-mono",
                                    "{upper}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
