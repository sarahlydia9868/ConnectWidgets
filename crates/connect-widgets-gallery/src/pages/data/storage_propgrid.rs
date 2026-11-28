use connect_widgets::{PropGridRow, PropertyGridEditor, StorageMeter, StorageSegment};
use dioxus::prelude::*;

use crate::sample_card::ControlSampleCard;

#[component]
pub fn StorageAndPropGridSection() -> Element {
    let mut props = use_signal(|| {
        vec![
            PropGridRow::text("name", "Shader", "Label", "SurfaceShader_v2"),
            PropGridRow::choice(
                "blend",
                "Shader",
                "Blend Mode",
                "Screen",
                vec!["Normal", "Screen", "Overlay", "ColorDodge"],
            ),
            PropGridRow::color("tint", "Shader", "Highlight Tint", "#38bdf8"),
            PropGridRow::number("ior", "Optics", "Index", 1.45, 1.0, 2.4, 0.05),
            PropGridRow::bool("bloom", "Optics", "Edge Highlight", true),
        ]
    });

    let segments = vec![
        StorageSegment::new("tex", "Textures", 2680.0, "#38bdf8"),
        StorageSegment::new("mesh", "Geometry", 1420.0, "#818cf8"),
        StorageSegment::new("audio", "Audio", 890.0, "#34d399"),
        StorageSegment::new("shd", "Shaders", 460.0, "#f59e0b"),
    ];

    rsx! {
        ControlSampleCard {
            full_span: true,
            title: "PropertyGridEditor & StorageMeter".to_string(),
            code: "PropertyGridEditor { rows: props(), on_change: move |next| props.set(next) }\nStorageMeter { segments, capacity_mb: 8192.0 }".to_string(),
            div {
                class: "cw-grid-2 cw-w-full",
                PropertyGridEditor {
                    title: "Property Grid".to_string(),
                    rows: props(),
                    on_change: move |next| props.set(next),
                }
                StorageMeter {
                    title: "VRAM Budget (8.00 GB)".to_string(),
                    segments,
                    capacity_mb: 8192.0,
                }
            }
        }
    }
}
