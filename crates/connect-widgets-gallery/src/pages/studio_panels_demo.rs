use connect_widgets::{
    BadgeSeverity, DockOrientation, HierarchyNode, HierarchyTree, IconName, InfoBadge, ToolDock,
    ToolDockItem,
};
use dioxus::prelude::*;

use crate::sample_card::ControlSampleCard;

#[component]
pub fn StudioPanelsDemoSection() -> Element {
    let mut active_tool = use_signal(|| "select".to_string());
    let mut selected_node = use_signal(|| Some("arm-r".to_string()));
    let mut nodes = use_signal(|| {
        vec![
            HierarchyNode::new("rig-root", "Character Rig")
                .with_subtitle("Group")
                .with_icon(IconName::Folder),
            HierarchyNode::new("torso", "Torso Sprite")
                .with_parent("rig-root")
                .with_subtitle("Mesh"),
            HierarchyNode::new("arm-r", "Right Arm")
                .with_parent("torso")
                .with_subtitle("Bone"),
            HierarchyNode::new("hand-r", "Hand Prop")
                .with_parent("arm-r")
                .with_subtitle("Sprite"),
            HierarchyNode::new("bg-card", "Backdrop Layer")
                .with_subtitle("Surface")
                .locked(true),
        ]
    });

    let tool_items = vec![
        ToolDockItem::new("select", "Select", IconName::MousePointer).with_shortcut("V"),
        ToolDockItem::new("transform", "Transform", IconName::Maximize).with_shortcut("Q"),
        ToolDockItem::new("rotate", "Rotate", IconName::RotateCcw).with_shortcut("R"),
        ToolDockItem::new("text", "Text", IconName::Type).with_shortcut("T"),
        ToolDockItem::new("inspect", "Zoom", IconName::Search).with_shortcut("Z"),
    ];

    rsx! {
        ControlSampleCard {
            full_span: true,
            title: "ToolDock & HierarchyTree (Shortcut Tool Palette & Reorderable Parent–Child Tree)".to_string(),
            description: "General-purpose tool switcher with shortcut badges (horizontal or vertical), paired with a drag-reorderable hierarchy tree (hold Alt while dropping to nest inside a parent, or toggle Eye / Lock per node).".to_string(),
            code: "ToolDock {\n    items: tool_items,\n    active_id: active_tool(),\n    on_select: Some(EventHandler::new(move |id| active_tool.set(id))),\n}\nHierarchyTree {\n    nodes: nodes(),\n    selected_id: selected_node(),\n    on_change: Some(EventHandler::new(move |next| nodes.set(next))),\n}".to_string(),
            div {
                class: "cw-stack",
                style: "gap:12px;",
                div {
                    class: "cw-row-between",
                    style: "flex-wrap:wrap;gap:10px;",
                    ToolDock {
                        items: tool_items,
                        active_id: active_tool(),
                        orientation: DockOrientation::Horizontal,
                        on_select: Some(EventHandler::new(move |id| active_tool.set(id))),
                    }
                    InfoBadge {
                        value: format!(
                            "Tool: {} · Node: {}",
                            active_tool(),
                            selected_node().unwrap_or_else(|| "none".into())
                        ),
                        severity: BadgeSeverity::Accent,
                    }
                }
                HierarchyTree {
                    nodes: nodes(),
                    selected_id: selected_node(),
                    on_select: Some(EventHandler::new(move |id| selected_node.set(Some(id)))),
                    on_change: Some(EventHandler::new(move |next| nodes.set(next))),
                }
            }
        }
    }
}
