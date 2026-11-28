pub mod canvas_stage;
pub mod code_views;
pub mod ik_rig;
pub mod media_transport;
pub mod node_curves;
pub mod panels;
pub mod pixel_nineslice;
pub mod spring_physics;
pub mod terminal_env;
pub mod timeline;
pub mod undo_macro;

use connect_widgets::{PivotTabs, SectionHeader, TabOption};
use dioxus::prelude::*;

use crate::sample_card::SampleGrid;

#[component]
pub fn StudioPage() -> Element {
    let mut section = use_signal(|| "code".to_string());

    rsx! {
        div {
            class: "cw-stack-lg cw-w-full",
            div {
                class: "cw-row-between",
                SectionHeader { title: "Code & Studio".to_string() }
                PivotTabs {
                    tabs: vec![
                        TabOption::new("code", "Code & Terminal"),
                        TabOption::new("canvas", "Canvas & Rigging"),
                        TabOption::new("timeline", "Timeline & Audio"),
                    ],
                    active_tab: section(),
                    on_change: move |t| section.set(t),
                }
            }

            match section().as_str() {
                "canvas" => rsx! { canvas_stage::CanvasStageSection {} },
                "timeline" => rsx! {
                    SampleGrid {
                        timeline::StudioTimelineSampleCard {}
                        media_transport::MediaTransportDemoSection {}
                    }
                },
                _ => rsx! {
                    SampleGrid {
                        code_views::CodeViewsSection {}
                        terminal_env::TerminalEnvDemoSection {}
                        undo_macro::UndoAndMacroDemoSection {}
                    }
                },
            }
        }
    }
}
