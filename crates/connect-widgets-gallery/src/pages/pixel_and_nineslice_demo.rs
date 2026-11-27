use connect_widgets::{NineSliceEditor, NineSliceInsets, TileGridEditor, TileGridModel};
use dioxus::prelude::*;

use crate::sample_card::ControlSampleCard;

fn initial_gem_grid() -> TileGridModel {
    let mut g = TileGridModel::new(12, 10);
    for (c, r, hex) in [
        (5, 1, "#38bdf8"), (6, 1, "#38bdf8"),
        (4, 2, "#38bdf8"), (5, 2, "#f8fafc"), (6, 2, "#6366f1"), (7, 2, "#6366f1"),
        (3, 3, "#38bdf8"), (4, 3, "#f8fafc"), (5, 3, "#38bdf8"), (6, 3, "#6366f1"), (7, 3, "#6366f1"), (8, 3, "#a855f7"),
        (3, 4, "#6366f1"), (4, 4, "#38bdf8"), (5, 4, "#6366f1"), (6, 4, "#6366f1"), (7, 4, "#a855f7"), (8, 4, "#a855f7"),
        (4, 5, "#6366f1"), (5, 5, "#6366f1"), (6, 5, "#a855f7"), (7, 5, "#a855f7"),
        (5, 6, "#a855f7"), (6, 6, "#ec4899"),
    ] {
        g.set(c, r, Some(hex.to_string()));
    }
    g
}

#[component]
pub fn PixelAndNineSliceDemoSection() -> Element {
    let mut grid = use_signal(initial_gem_grid);
    let mut insets = use_signal(NineSliceInsets::default);

    rsx! {
        ControlSampleCard {
            full_span: true,
            title: "TileGridEditor (Symmetry Pixel & Tilemap Painter with BFS Flood Fill)".to_string(),
            description: "Click and drag to paint sprites or tilemaps with Mirror X / Mirror Y symmetry, BFS Flood Fill Bucket, Eyedropper color pickup, and frosted color popover.".to_string(),
            code: "TileGridEditor {\n    model: grid(),\n    on_change: Some(EventHandler::new(move |next| grid.set(next))),\n}".to_string(),
            TileGridEditor {
                model: grid(),
                on_change: Some(EventHandler::new(move |next| grid.set(next))),
            }
        }

        ControlSampleCard {
            full_span: true,
            title: "NineSliceEditor (Scalable UI Sprite Border Slicer)".to_string(),
            description: "Drag the 4 cyan inset guides (Left, Right, Top, Bottom) to define unstretched corner regions and inspect live frame scaling.".to_string(),
            code: "NineSliceEditor {\n    value: insets(),\n    on_change: Some(EventHandler::new(move |next| insets.set(next))),\n}".to_string(),
            NineSliceEditor {
                value: insets(),
                on_change: Some(EventHandler::new(move |next| insets.set(next))),
            }
        }
    }
}
