use connect_widgets::{
    AssetTile, AssetTileGrid, BadgeSeverity, BlendMode, DockOrientation, GridSlicePreview,
    HierarchyNode, HierarchyTree, IconName, InfoBadge, LayerStackEntry, LayerStackPanel,
    SliceGridSpec, ToolDock, ToolDockItem,
};
use dioxus::prelude::*;

use crate::sample_card::ControlSampleCard;

fn sheet_svg_uri() -> String {
    "data:image/svg+xml;utf8,\
    <svg xmlns='http://www.w3.org/2000/svg' width='384' height='192' viewBox='0 0 384 192'>\
    <g fill-opacity='0.88'>\
    <circle cx='52' cy='50' r='26' fill='%2338bdf8'/>\
    <circle cx='144' cy='46' r='28' fill='%236366f1'/>\
    <circle cx='240' cy='42' r='30' fill='%23a855f7'/>\
    <circle cx='332' cy='50' r='26' fill='%23ec4899'/>\
    <rect x='28' y='118' width='48' height='48' rx='12' fill='%2310b981'/>\
    <rect x='120' y='114' width='52' height='52' rx='14' fill='%2314b8a6'/>\
    <rect x='214' y='118' width='48' height='48' rx='12' fill='%23f59e0b'/>\
    <rect x='308' y='120' width='46' height='46' rx='12' fill='%23f43f5e'/>\
    </g></svg>"
        .to_string()
}

#[component]
pub fn StudioPanelsDemoSection() -> Element {
    let mut active_tool = use_signal(|| "select".to_string());
    let mut selected_node = use_signal(|| Some("arm-r".to_string()));
    let mut selected_asset = use_signal(|| Some("spr-hero".to_string()));
    let mut last_inserted = use_signal(|| "None yet".to_string());
    let mut slice_spec = use_signal(SliceGridSpec::default);
    let mut selected_slices = use_signal(|| vec![0_usize, 1, 2, 3]);
    let mut comp_layers = use_signal(|| {
        vec![
            LayerStackEntry::new("l-glow", "Specular Rim Highlight", "#38bdf8")
                .with_blend(BlendMode::Screen)
                .with_opacity(82.0),
            LayerStackEntry::new("l-char", "Hero Character Pass", "#6366f1")
                .with_blend(BlendMode::Normal)
                .with_opacity(100.0),
            LayerStackEntry::new("l-ao", "Contact Shadow Pass", "#a855f7")
                .with_blend(BlendMode::Multiply)
                .with_opacity(64.0),
        ]
    });
    let mut sel_comp_layer = use_signal(|| Some("l-glow".to_string()));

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

    let asset_tiles = vec![
        AssetTile::new("spr-hero", "Hero Idle", "#38bdf8")
            .with_category("Characters")
            .with_dimensions(128, 128),
        AssetTile::new("spr-run", "Hero Sprint", "#6366f1")
            .with_category("Characters")
            .with_dimensions(128, 128),
        AssetTile::new("fx-spark", "Burst Spark", "#f59e0b")
            .with_category("VFX")
            .with_dimensions(96, 96),
        AssetTile::new("ui-badge", "Glass Pill", "#10b981")
            .with_category("UI")
            .with_dimensions(240, 64),
    ];

    rsx! {
        ControlSampleCard {
            full_span: true,
            title: "ToolDock & HierarchyTree (Shortcut Tool Palette & Reorderable Parent–Child Tree)".to_string(),
            description: "General-purpose tool switcher with shortcut badges, paired with a drag-reorderable hierarchy tree (hold Alt while dropping to nest inside a parent, or toggle Eye / Lock per node).".to_string(),
            code: "ToolDock { items: tool_items, active_id: active_tool() }\nHierarchyTree { nodes: nodes(), selected_id: selected_node() }".to_string(),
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

        ControlSampleCard {
            full_span: true,
            title: "LayerStackPanel & BlendMode (Compositor Blend Stack)".to_string(),
            description: "Compositing layer stack with CSS mix-blend-mode selector (Normal, Multiply, Screen, Overlay, Color Dodge, Difference), per-layer opacity slider, Eye/Lock toggles, and z-order reordering.".to_string(),
            code: "LayerStackPanel {\n    layers: comp_layers(),\n    selected_id: sel_comp_layer(),\n    on_change: Some(EventHandler::new(move |next| comp_layers.set(next))),\n}".to_string(),
            LayerStackPanel {
                layers: comp_layers(),
                selected_id: sel_comp_layer(),
                on_select: Some(EventHandler::new(move |id| sel_comp_layer.set(Some(id)))),
                on_change: Some(EventHandler::new(move |next| comp_layers.set(next))),
            }
        }

        ControlSampleCard {
            full_span: true,
            title: "AssetTileGrid & GridSlicePreview (Asset Browser & Region-Grid Sheet Slicer)".to_string(),
            description: "Filterable transparency-aware asset browser grid paired with an interactive Rows × Columns region slicer for spritesheets, icon atlases, and tilemaps.".to_string(),
            code: "AssetTileGrid {\n    tiles: asset_tiles,\n    selected_id: selected_asset(),\n    action_label: Some(\"Insert\".into()),\n}\nGridSlicePreview {\n    spec: slice_spec(),\n    selected_indices: selected_slices(),\n}".to_string(),
            div {
                class: "cw-stack",
                style: "gap:14px;",
                div {
                    class: "cw-row-between",
                    span { class: "cw-label-caps", "Asset Browser" }
                    InfoBadge {
                        value: format!(
                            "Last action: {} · Selected frames: {}",
                            last_inserted(),
                            selected_slices().len()
                        ),
                        severity: BadgeSeverity::Neutral,
                    }
                }
                AssetTileGrid {
                    tiles: asset_tiles,
                    selected_id: selected_asset(),
                    action_label: Some("Insert".to_string()),
                    on_select: Some(EventHandler::new(move |id| selected_asset.set(Some(id)))),
                    on_activate: Some(EventHandler::new(move |id| last_inserted.set(format!("Inserted {id}")))),
                }
                GridSlicePreview {
                    spec: slice_spec(),
                    image_src: Some(sheet_svg_uri()),
                    selected_indices: selected_slices(),
                    on_change_spec: Some(EventHandler::new(move |s| slice_spec.set(s))),
                    on_select_slices: Some(EventHandler::new(move |sel| selected_slices.set(sel))),
                }
            }
        }
    }
}
