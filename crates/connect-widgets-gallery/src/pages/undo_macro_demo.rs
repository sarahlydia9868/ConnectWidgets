use connect_widgets::{
    push_history_branch, HistoryEntry, MacroActionItem, MacroActionStrip, UndoHistoryPanel,
};
use dioxus::prelude::*;

use crate::sample_card::ControlSampleCard;

#[component]
pub fn UndoAndMacroDemoSection() -> Element {
    let mut stack = use_signal(|| {
        vec![
            HistoryEntry::new("h1", "Import Sprite Sheet", "10:14:02", "12 slices"),
            HistoryEntry::new("h2", "Rotate Hero +15°", "10:14:19", "Δrot +15°"),
            HistoryEntry::new("h3", "Relocate Stationary Pivot", "10:14:41", "pivot (0.2, 0.8)"),
            HistoryEntry::new("h4", "Apply Frosted Glow Layer", "10:15:05", "Screen 80%"),
        ]
    });
    let mut cursor = use_signal(|| 3_usize);

    let macros = vec![
        MacroActionItem::new("align-pixel", "Snap Pixel Grid", 4).with_shortcut("Alt+G"),
        MacroActionItem::new("norm-lufs", "Normalize -14 LUFS", 3).with_shortcut("Alt+N"),
        MacroActionItem::new("bake-9s", "Bake 9-Slice Atlas", 6),
    ];

    rsx! {
        ControlSampleCard {
            full_span: true,
            title: "UndoHistoryPanel & MacroActionStrip".to_string(),
            description: "Click any snapshot to time-travel non-destructively, then trigger a batch studio macro to observe automatic history branching.".to_string(),
            code: "UndoHistoryPanel { entries: stack(), cursor: cursor(), on_jump: move |idx| cursor.set(idx) }\nMacroActionStrip { macros, on_trigger: move |id| {} }".to_string(),
            div {
                class: "cw-grid-2 cw-w-full",
                UndoHistoryPanel {
                    entries: stack(),
                    cursor: cursor(),
                    on_jump: move |idx| cursor.set(idx),
                }
                MacroActionStrip {
                    macros,
                    on_trigger: move |macro_id: String| {
                        let cur_list = stack();
                        let cur_idx = cursor();
                        let next_id = format!("m-{}", cur_list.len() + 1);
                        let (next_stack, next_cur) = push_history_branch(
                            &cur_list,
                            cur_idx,
                            HistoryEntry::new(
                                next_id,
                                format!("Macro: {macro_id}"),
                                "Just now",
                                "batch op",
                            ),
                        );
                        stack.set(next_stack);
                        cursor.set(next_cur);
                    },
                }
            }
        }
    }
}
