use connect_widgets::{
    AspectRatioBox, BentoGrid, BentoTile, Card, Carousel, CarouselSlide, DevicePreset, IconName,
    ProgressBar, ResponsiveViewportFrame, Sparkline,
};
use dioxus::prelude::*;

use crate::sample_card::ControlSampleCard;

#[component]
pub fn LayoutBentoSection() -> Element {
    rsx! {
        ControlSampleCard {
            full_span: true,
            title: "Carousel".to_string(),
            code: "Carousel {\n    slides: vec![CarouselSlide::new(\"s1\", \"Overview\", \"Multi-platform shell\", \"#38bdf8\")],\n}".to_string(),
            Carousel {
                slides: vec![
                    CarouselSlide::new("c1", "Layered Surfaces", "Pseudo-layer backdrop blur keeps fixed menus unclipped.", "#38bdf8")
                        .with_badge("Architecture"),
                    CarouselSlide::new("c2", "System Accent Sync", "Follows OS palettes on Windows and Android automatically.", "#6366f1")
                        .with_badge("OS Sync"),
                    CarouselSlide::new("c3", "2D Matrix Transform", "Corner rotation, edge skew, and stationary pivot math.", "#10b981")
                        .with_badge("2D Math"),
                ],
            }
        }

        ControlSampleCard {
            full_span: true,
            title: "BentoGrid & BentoTile".to_string(),
            code: "BentoGrid {\n    BentoTile { col_span: 2, title: \"Throughput\".into(), Sparkline { data } }\n    BentoTile { title: \"Coverage\".into(), ProgressBar { value: 100.0 } }\n}".to_string(),
            BentoGrid {
                BentoTile {
                    col_span: 2,
                    title: "Frame Throughput".to_string(),
                    icon: Some(IconName::Sparkles),
                    badge: Some("0.42 ms".to_string()),
                    Sparkline { data: vec![58.0, 60.0, 59.5, 61.0, 62.0, 60.4, 63.0] }
                }
                BentoTile {
                    title: "Embedded Stylesheets".to_string(),
                    icon: Some(IconName::Layers),
                    badge: Some("100% Rust".to_string()),
                    ProgressBar { value: 100.0, show_value_label: true }
                }
            }
        }

        ControlSampleCard {
            full_span: true,
            title: "ResponsiveViewportFrame & AspectRatioBox".to_string(),
            code: "ResponsiveViewportFrame {\n    default_preset: DevicePreset::Mobile,\n    AspectRatioBox { ratio: 16.0 / 9.0, \"16:9 Stage\" }\n}".to_string(),
            ResponsiveViewportFrame {
                default_preset: DevicePreset::Tablet,
                div {
                    class: "cw-stack-sm",
                    Card {
                        style: "padding:12px;border-radius:14px;".to_string(),
                        div { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "Responsive Preview" }
                    }
                    AspectRatioBox {
                        ratio: 16.0 / 9.0,
                        style: "display:flex;align-items:center;justify-content:center;background:rgba(56,189,248,0.12);".to_string(),
                        span { class: "cw-mono cw-text-xs cw-text-fg", "16 : 9 AspectRatioBox" }
                    }
                }
            }
        }
    }
}
