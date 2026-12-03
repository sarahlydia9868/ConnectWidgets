use connect_widgets::{BentoGrid, BentoTile, Carousel, CarouselSlide, IconName, ProgressBar, Sparkline};
use dioxus::prelude::*;

use crate::sample_card::ControlSampleCard;

#[component]
pub fn LayoutBentoSection() -> Element {
    rsx! {
        ControlSampleCard {
            title: "Carousel".to_string(),
            code: "Carousel {\n    slides: vec![CarouselSlide::new(\"s1\", \"Overview\", \"Multi-platform shell\", \"#38bdf8\")],\n}".to_string(),
            Carousel {
                slides: vec![
                    CarouselSlide::new("c1", "Layered Surfaces", "Pseudo-layer backdrop blur keeps fixed menus unclipped.", "#38bdf8")
                        .with_badge("Architecture"),
                    CarouselSlide::new("c2", "System Accent Sync", "Follows OS palettes on Windows and Android automatically.", "#6366f1")
                        .with_badge("OS Sync"),
                    CarouselSlide::new("c3", "Zero External Bundlers", "Embedded CSS tokens ship directly inside the crate.", "#10b981")
                        .with_badge("Self-Contained"),
                ],
            }
        }

        ControlSampleCard {
            title: "BentoGrid & BentoTile".to_string(),
            code: "BentoGrid {\n    BentoTile { col_span: 2, title: \"Throughput\".into(), Sparkline { data } }\n    BentoTile { title: \"Coverage\".into(), ProgressBar { value: 100.0 } }\n}".to_string(),
            BentoGrid {
                BentoTile {
                    col_span: 2,
                    title: "Frame Throughput".to_string(),
                    icon: Some(IconName::Compass),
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
    }
}
