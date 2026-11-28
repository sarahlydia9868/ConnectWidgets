use connect_widgets::{
    AspectRatioBox, BentoGrid, BentoTile, Carousel, CarouselSlide, DevicePreset, GlassCard,
    IconName, ProgressBar, ResponsiveViewportFrame, Sparkline,
};
use dioxus::prelude::*;

use crate::sample_card::ControlSampleCard;

#[component]
pub fn LayoutBentoDemoSection() -> Element {
    rsx! {
        ControlSampleCard {
            full_span: true,
            title: "Carousel (Spring-Animated Frosted Slide Deck)".to_string(),
            description: "Navigate slides with Previous / Next frosted pills, indicator dots, or Left / Right arrow keys.".to_string(),
            code: "Carousel {\n    slides: vec![CarouselSlide::new(\"s1\", \"Liquid Glass\", \"Refractive acrylic\", \"#38bdf8\")],\n}".to_string(),
            Carousel {
                slides: vec![
                    CarouselSlide::new(
                        "c1",
                        "Refractive Liquid Glass Surfaces",
                        "Backdrop blur is isolated on pseudo-layers so floating popovers and context menus never clip.",
                        "#38bdf8",
                    )
                    .with_badge("Architecture"),
                    CarouselSlide::new(
                        "c2",
                        "Windows & Android System Accent Sync",
                        "Follows WinRT UISettings and Material You dynamic palettes with automatic WCAG contrast protection.",
                        "#6366f1",
                    )
                    .with_badge("OS Sync"),
                    CarouselSlide::new(
                        "c3",
                        "Stationary 2D Matrix Transform Gizmo",
                        "Corner rotation, 4-edge skew, and exact (M - I)Δo pivot relocation with sub-nanometer precision.",
                        "#10b981",
                    )
                    .with_badge("2D Math"),
                ],
            }
        }

        ControlSampleCard {
            full_span: true,
            title: "BentoGrid & BentoTile (Multi-Span Spotlight Dashboard Grid)".to_string(),
            description: "Composable 1×1, 2×1, and 1×2 frosted Bento tiles with pointer-tracked radial spotlight glow.".to_string(),
            code: "BentoGrid {\n    BentoTile { col_span: 2, title: \"Throughput\".into(), Sparkline { data } }\n    BentoTile { title: \"Memory\".into(), ProgressBar { value: 42.0 } }\n}".to_string(),
            BentoGrid {
                BentoTile {
                    col_span: 2,
                    title: "Frame Compositor Throughput".to_string(),
                    subtitle: Some("Sustained 60 FPS VirtualDom patch batching across translucent layers.".to_string()),
                    icon: Some(IconName::Sparkles),
                    badge: Some("0.42 ms".to_string()),
                    Sparkline { data: vec![58.0, 60.0, 59.5, 61.0, 62.0, 60.4, 63.0] }
                }
                BentoTile {
                    title: "Zero-Node CSS".to_string(),
                    subtitle: Some("15 modular stylesheets embedded at compile time.".to_string()),
                    icon: Some(IconName::Layers),
                    badge: Some("100% Rust".to_string()),
                    ProgressBar { value: 100.0, show_value_label: true }
                }
            }
        }

        ControlSampleCard {
            full_span: true,
            title: "ResponsiveViewportFrame & AspectRatioBox".to_string(),
            description: "Switch Mobile, Tablet, and Fluid Desktop bezels with Portrait/Landscape rotation and zoom scaling around live Dioxus layouts.".to_string(),
            code: "ResponsiveViewportFrame {\n    default_preset: DevicePreset::Mobile,\n    AspectRatioBox { ratio: 16.0 / 9.0, \"16:9 Stage\" }\n}".to_string(),
            ResponsiveViewportFrame {
                default_preset: DevicePreset::Tablet,
                div {
                    class: "cw-stack-sm",
                    GlassCard {
                        style: "padding:12px;border-radius:14px;".to_string(),
                        div { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "Adaptive Liquid Glass Preview" }
                        p { class: "cw-text-xs cw-text-muted", "Resize or rotate the device bezel above to verify responsive card reflow." }
                    }
                    AspectRatioBox {
                        ratio: 16.0 / 9.0,
                        style: "display:flex;align-items:center;justify-content:center;background:rgba(56,189,248,0.12);".to_string(),
                        span { class: "cw-mono cw-text-xs cw-text-fg", "16 : 9 Locked AspectRatioBox" }
                    }
                }
            }
        }
    }
}
