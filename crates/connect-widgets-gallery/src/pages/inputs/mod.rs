pub mod color_and_knobs;
pub mod controls;
pub mod fields_and_pickers;
pub mod harmony_levels;

use connect_widgets::{PivotTabs, SectionHeader, TabOption};
use dioxus::prelude::*;

#[component]
pub fn InputsPage() -> Element {
    let mut section = use_signal(|| "controls".to_string());

    rsx! {
        div {
            class: "cw-stack-lg cw-w-full",
            div {
                class: "cw-row-between",
                SectionHeader { title: "Inputs & Pickers".to_string() }
                PivotTabs {
                    tabs: vec![
                        TabOption::new("controls", "Buttons & Selection"),
                        TabOption::new("fields", "Text & Date Pickers"),
                        TabOption::new("color", "Color & Parameters"),
                    ],
                    active_tab: section(),
                    on_change: move |t| section.set(t),
                }
            }

            match section().as_str() {
                "fields" => rsx! { fields_and_pickers::FieldsAndPickersSection {} },
                "color" => rsx! {
                    crate::sample_card::SampleGrid {
                        color_and_knobs::ColorStudioDemoSection {}
                        harmony_levels::HarmonyAndLevelsDemoSection {}
                    }
                },
                _ => rsx! { controls::BasicControlsSection {} },
            }
        }
    }
}
