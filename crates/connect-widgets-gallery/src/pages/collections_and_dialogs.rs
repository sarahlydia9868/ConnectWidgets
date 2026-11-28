use connect_widgets::{
    BadgeSeverity, Button, ButtonVariant, ColumnAlign, CommandPalette, CommandPaletteItem,
    ContentDialog, ContextMenuArea, DataTable, FlyoutMenuItem, Icon, IconName, ListItem, ListView,
    MenuFlyout, PieSliceItem, Popover, PresenceStatus, PropertyEntry, PropertyList, RadialPieMenu,
    RadialPieMenuArea, SectionHeader, TableCell, TableColumn, TableRow, TagChip, TeachingTip,
    Tooltip, TourSpotlightCard, TourStep, TreeNode, TreeView,
};
use dioxus::prelude::*;

use crate::sample_card::{ControlSampleCard, SampleGrid};

#[component]
pub fn CollectionsPage() -> Element {
    let mut selected_rows = use_signal(|| vec!["1".to_string()]);
    let mut selected_node = use_signal(|| "win".to_string());
    let mut selected_member = use_signal(|| "m1".to_string());
    let mut tags = use_signal(|| {
        vec![
            "Frosted Glass".to_string(),
            "Zero-Node CSS".to_string(),
            "Cross-Platform".to_string(),
            "Resizable".to_string(),
        ]
    });

    rsx! {
        div {
            class: "cw-stack-lg cw-w-full",
            SectionHeader {
                title: "Collections & Data".to_string(),
                subtitle: Some("Sortable data tables, nested tree views, selectable list views, and tag chips.".to_string()),
            }

            SampleGrid {
                ControlSampleCard {
                    full_span: true,
                    title: "DataTable".to_string(),
                    description: "Click column headers to sort ascending/descending and select individual or all rows.".to_string(),
                    code: "DataTable {\n    selectable: true,\n    selected_row_ids: selected_rows(),\n    on_selection_change: Some(EventHandler::new(move |ids| selected_rows.set(ids))),\n    columns: cols,\n    rows: rows,\n}".to_string(),
                    DataTable {
                        selectable: true,
                        selected_row_ids: selected_rows(),
                        on_selection_change: Some(EventHandler::new(move |ids| selected_rows.set(ids))),
                        columns: vec![
                            TableColumn::new("name", "Component", true),
                            TableColumn::new("cat", "Category", true),
                            TableColumn::new("size", "Footprint", true).with_align(ColumnAlign::Right),
                            TableColumn::new("status", "Channel", false).with_align(ColumnAlign::Center),
                        ],
                        rows: vec![
                            TableRow {
                                id: "1".into(),
                                cells: vec![
                                    TableCell::plain("ResizableWindow").bold(),
                                    TableCell::plain("Windows"),
                                    TableCell::plain("4.4").mono(),
                                    TableCell::badge("Stable", BadgeSeverity::Success),
                                ],
                            },
                            TableRow {
                                id: "2".into(),
                                cells: vec![
                                    TableCell::plain("NavigationView").bold(),
                                    TableCell::plain("Navigation"),
                                    TableCell::plain("4.2").mono(),
                                    TableCell::badge("Stable", BadgeSeverity::Success),
                                ],
                            },
                            TableRow {
                                id: "3".into(),
                                cells: vec![
                                    TableCell::plain("DataTable").bold(),
                                    TableCell::plain("Collections"),
                                    TableCell::plain("3.8").mono(),
                                    TableCell::badge("Stable", BadgeSeverity::Success),
                                ],
                            },
                            TableRow {
                                id: "4".into(),
                                cells: vec![
                                    TableCell::plain("TeachingTip").bold(),
                                    TableCell::plain("Flyouts"),
                                    TableCell::plain("2.4").mono(),
                                    TableCell::badge("Beta", BadgeSeverity::Caution),
                                ],
                            },
                        ],
                    }
                }

                ControlSampleCard {
                    full_span: true,
                    title: "TreeView, ListView & TagChip".to_string(),
                    description: "Hierarchical tree explorer, rich item list, and removable chips.".to_string(),
                    code: "TreeView { nodes: tree, selected_id: Some(selected_node()), on_select_node: move |id| selected_node.set(id) }\nListView { items: members, selected_id: Some(selected_member()), on_select: move |id| selected_member.set(id) }".to_string(),
                    div {
                        class: "cw-grid-2",
                        TreeView {
                            default_expanded_ids: vec!["crates".into(), "overlays".into()],
                            selected_id: Some(selected_node()),
                            on_select_node: move |id| selected_node.set(id),
                            nodes: vec![TreeNode::new("crates", "crates/connect-widgets")
                                .with_icon(IconName::Folder)
                                .with_children(vec![
                                    TreeNode::new("overlays", "src/overlays")
                                        .with_icon(IconName::Folder)
                                        .with_children(vec![
                                            TreeNode::new("win", "resizable_window.rs").with_icon(IconName::FileCode),
                                            TreeNode::new("flt", "floating_window.rs").with_icon(IconName::FileCode),
                                        ]),
                                    TreeNode::new("lib", "src/lib.rs").with_icon(IconName::FileCode),
                                ])],
                        }

                        div {
                            class: "cw-stack-md",
                            ListView {
                                selected_id: Some(selected_member()),
                                on_select: move |id| selected_member.set(id),
                                items: vec![
                                    ListItem::new("m1", "Sarah Lydia")
                                        .with_subtitle("Design Systems Lead")
                                        .with_avatar("Sarah Lydia", PresenceStatus::Online),
                                    ListItem::new("m2", "Alex Morgan")
                                        .with_subtitle("Rust Systems Engineer")
                                        .with_avatar("Alex Morgan", PresenceStatus::Busy),
                                ],
                            }

                            div {
                                class: "cw-row-wrap",
                                for tag in tags.read().clone() {
                                    {
                                        let t_lbl = tag.clone();
                                        let t_rm = tag.clone();
                                        rsx! {
                                            TagChip {
                                                key: "{t_lbl}",
                                                label: t_lbl,
                                                on_remove: Some(EventHandler::new(move |_| {
                                                    tags.write().retain(|x| x != &t_rm);
                                                })),
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                ControlSampleCard {
                    full_span: true,
                    title: "PropertyList".to_string(),
                    description: "Structured frosted-glass key-value inspector rows with monospace formatting, severity badges, and one-click copy.".to_string(),
                    code: "PropertyList {\n    title: Some(\"Runtime Descriptor\".into()),\n    entries: vec![PropertyEntry::new(\"id\", \"Package\", \"connect-widgets\").mono().copyable()],\n}".to_string(),
                    PropertyList {
                        title: Some("Workspace Crate Metadata".to_string()),
                        entries: vec![
                            PropertyEntry::new("pkg", "Crate Name", "connect-widgets").mono().copyable(),
                            PropertyEntry::new("framework", "UI Runtime", "Dioxus 0.6 VirtualDom"),
                            PropertyEntry::new("targets", "Targets", "Desktop · Web · Android · iOS"),
                            PropertyEntry::new("safety", "Unsafe Code Policy", "Forbid")
                                .with_badge(BadgeSeverity::Success),
                        ],
                    }
                }

                crate::pages::collections_studio_demo::CollectionsStudioDemoSection {}

                crate::pages::json_and_transfer_demo::JsonAndTransferDemoSection {}

                crate::pages::storage_propgrid_demo::StorageAndPropGridDemoSection {}

                crate::pages::charts_and_kanban_demo::KanbanAndVirtualLogDemoSection {}
            }
        }
    }
}

#[component]
pub fn DialogsFlyoutsPage() -> Element {
    let mut dialog_open = use_signal(|| false);
    let mut palette_open = use_signal(|| false);
    let mut tip_open = use_signal(|| true);
    let mut menu_result = use_signal(|| "None".to_string());
    let mut ctx_result = use_signal(|| "Right-click the frosted canvas".to_string());
    let mut radial_open = use_signal(|| false);
    let mut radial_result = use_signal(|| "Right-click or click Open Pie".to_string());
    let mut tour_open = use_signal(|| true);
    let mut tour_step = use_signal(|| 0_usize);

    let pie_slices = vec![
        PieSliceItem::new("Duplicate", "Duplicate")
            .with_icon(IconName::Copy)
            .with_shortcut("Ctrl+D"),
        PieSliceItem::new("Keyframe", "Keyframe")
            .with_icon(IconName::Diamond)
            .with_shortcut("K"),
        PieSliceItem::new("Split Clip", "Split")
            .with_icon(IconName::Scissors)
            .with_shortcut("Ctrl+K"),
        PieSliceItem::new("Inspect", "Inspect")
            .with_icon(IconName::Sliders)
            .with_shortcut("I"),
        PieSliceItem::new("Lock", "Lock")
            .with_icon(IconName::Lock)
            .with_shortcut("L"),
        PieSliceItem::new("Delete", "Delete")
            .with_icon(IconName::Trash)
            .with_shortcut("Del")
            .danger(),
    ];

    rsx! {
        div {
            class: "cw-stack-lg cw-w-full",
            SectionHeader {
                title: "Dialogs & Flyouts".to_string(),
                subtitle: Some("Frosted glass modal dialogs, spotlight command palettes, right-click context menus, popovers, tooltips, and teaching tips.".to_string()),
            }

            SampleGrid {
                ControlSampleCard {
                    title: "ContentDialog & ModalDialog".to_string(),
                    description: "Frosted glass modal dialog with primary/secondary actions, scrim click, and Escape dismissal.".to_string(),
                    code: "ContentDialog {\n    is_open: dialog_open(),\n    on_close: move |_| dialog_open.set(false),\n    on_dismiss: Some(EventHandler::new(move |_| dialog_open.set(false))),\n    title: \"Publish Crate?\",\n    primary_button_text: Some(\"Publish\".into()),\n    \"All verification suites passed.\"\n}".to_string(),
                    Button {
                        variant: ButtonVariant::Accent,
                        onclick: move |_| dialog_open.set(true),
                        "Open ContentDialog"
                    }
                }

                ControlSampleCard {
                    title: "CommandPalette & ContextMenuArea".to_string(),
                    description: "Keyboard-driven spotlight command launcher and viewport-clamped right-click context menu region.".to_string(),
                    code: "CommandPalette { is_open: open(), on_close: move |_| open.set(false), items: cmds, on_select: move |id| {} }\nContextMenuArea { items: ctx_items, on_select: move |id| {}, SurfaceRegion {} }".to_string(),
                    div {
                        class: "cw-stack-md cw-w-full",
                        div {
                            class: "cw-row-wrap",
                            Button {
                                variant: ButtonVariant::Accent,
                                left_icon: Some(IconName::Search),
                                onclick: move |_| palette_open.set(true),
                                "Open CommandPalette"
                            }
                            span { class: "cw-mono cw-text-xs cw-text-muted", "{ctx_result}" }
                        }
                        ContextMenuArea {
                            items: vec![
                                FlyoutMenuItem::new("Inspect Element", "Inspect Element")
                                    .with_icon(IconName::Code)
                                    .with_shortcut("Ctrl+Shift+I"),
                                FlyoutMenuItem::new("Copy Style Tokens", "Copy Style Tokens")
                                    .with_icon(IconName::Copy)
                                    .with_shortcut("Ctrl+C"),
                                FlyoutMenuItem::new("Reset Workspace", "Reset Workspace")
                                    .with_icon(IconName::Trash)
                                    .danger_with_divider(),
                            ],
                            on_select: move |action| ctx_result.set(format!("Context action: {action}")),
                            div {
                                class: "cw-card cw-row",
                                style: "border-radius:16px;padding:18px 20px;border-style:dashed;justify-content:center;gap:10px;user-select:none;",
                                Icon { name: IconName::MousePointer, size: 16, class: "cw-text-accent".to_string() }
                                span {
                                    class: "cw-text-xs cw-text-muted",
                                    "Right-click anywhere inside this frosted surface to open ContextMenuArea"
                                }
                            }
                        }
                    }
                }

                ControlSampleCard {
                    title: "Popover, MenuFlyout, Tooltip & TeachingTip".to_string(),
                    description: "Anchored overlays with smart viewport flip and crisp entrance animations.".to_string(),
                    code: "Popover { label: \"Open Popover\", PopoverContent {} }\nMenuFlyout { label: \"Context Menu\", items: items, on_select: move |id| {} }\nTooltip { text: \"Shortcut: Ctrl+S\", Button { \"Hover Me\" } }".to_string(),
                    div {
                        class: "cw-stack-md cw-w-full",
                        div {
                            class: "cw-row-wrap",
                            Popover {
                                label: "Open Popover".to_string(),
                                div {
                                    class: "cw-stack-xs cw-text-xs",
                                    div { class: "cw-text-fg", style: "font-weight:700;", "Quick Filter Flyout" }
                                    p { class: "cw-text-muted", "Anchored frosted glass container with automatic card z-index elevation." }
                                }
                            }

                            MenuFlyout {
                                label: "Context Menu".to_string(),
                                items: vec![
                                    FlyoutMenuItem::new("Rename", "Rename").with_icon(IconName::Edit).with_shortcut("F2"),
                                    FlyoutMenuItem::new("Duplicate", "Duplicate").with_icon(IconName::Copy).with_shortcut("Ctrl+D"),
                                    FlyoutMenuItem::new("Delete", "Delete").with_icon(IconName::Trash).danger_with_divider(),
                                ],
                                on_select: move |id| menu_result.set(id),
                            }

                            Tooltip {
                                text: "Instant hover tooltip".to_string(),
                                Button { variant: ButtonVariant::Outline, "Hover for Tooltip" }
                            }

                            if !tip_open() {
                                Button {
                                    variant: ButtonVariant::Subtle,
                                    onclick: move |_| tip_open.set(true),
                                    "Show TeachingTip"
                                }
                            }

                            span { class: "cw-mono cw-text-xs cw-text-muted", "Selected: {menu_result}" }
                        }

                        TeachingTip {
                            is_open: tip_open(),
                            on_close: move |_| tip_open.set(false),
                            icon: Some(IconName::Lightbulb),
                            title: "Pro Tip: Smart Collision Flip".to_string(),
                            subtitle: "Anchored dropdowns and menus measure viewport coordinates and flip upward near screen edges.".to_string(),
                            action_label: Some("Acknowledge".to_string()),
                            on_action: Some(EventHandler::new(move |_| menu_result.set("Acknowledged Tip".into()))),
                        }
                    }
                }

                ControlSampleCard {
                    full_span: true,
                    title: "RadialPieMenu & RadialPieMenuArea (Circular Frosted Marking Menu)".to_string(),
                    description: "Pure-Rust SVG annular radial menu around the cursor for rapid creative tool switching. Right-click inside the pad or click Open Radial Pie Menu.".to_string(),
                    code: "RadialPieMenuArea {\n    slices: pie_slices,\n    on_select: move |id| radial_result.set(id),\n    CanvasTarget {}\n}".to_string(),
                    div {
                        class: "cw-stack-sm cw-w-full",
                        div {
                            class: "cw-row-wrap",
                            Button {
                                variant: ButtonVariant::Accent,
                                left_icon: Some(IconName::Compass),
                                onclick: move |_| radial_open.set(true),
                                "Open Radial Pie Menu"
                            }
                            span { class: "cw-mono cw-text-xs cw-text-muted", "{radial_result}" }
                        }
                        RadialPieMenuArea {
                            slices: pie_slices.clone(),
                            on_select: move |id| radial_result.set(format!("Pie slice: {id}")),
                            div {
                                class: "cw-card cw-row",
                                style: "border-radius:16px;padding:22px;border-style:dashed;justify-content:center;gap:10px;user-select:none;",
                                Icon { name: IconName::Compass, size: 16, class: "cw-text-accent".to_string() }
                                span {
                                    class: "cw-text-xs cw-text-muted",
                                    "Right-click anywhere inside this frosted region to summon the 6-slice RadialPieMenu at cursor"
                                }
                            }
                        }
                        RadialPieMenu {
                            is_open: radial_open(),
                            center: (420.0, 320.0),
                            slices: pie_slices,
                            on_select: move |id| radial_result.set(format!("Pie slice: {id}")),
                            on_close: move |_| radial_open.set(false),
                        }
                    }
                }

                ControlSampleCard {
                    full_span: true,
                    title: "TourSpotlightCard (Multi-Step Product Walkthrough)".to_string(),
                    description: "Interactive guided feature walkthrough card with animated step pill dots, Back / Next / Skip controls, and restart trigger.".to_string(),
                    code: "TourSpotlightCard {\n    is_open: tour_open(),\n    steps: tour_steps,\n    active_step: tour_step(),\n    on_step_change: Some(EventHandler::new(move |i| tour_step.set(i))),\n    on_finish: Some(EventHandler::new(move |_| tour_open.set(false))),\n}".to_string(),
                    div {
                        class: "cw-stack-sm cw-w-full",
                        if !tour_open() {
                            Button {
                                variant: ButtonVariant::Accent,
                                left_icon: Some(IconName::Sparkles),
                                onclick: move |_| {
                                    tour_step.set(0);
                                    tour_open.set(true);
                                },
                                "Restart Feature Walkthrough"
                            }
                        }
                        TourSpotlightCard {
                            is_open: tour_open(),
                            active_step: tour_step(),
                            on_step_change: Some(EventHandler::new(move |i| tour_step.set(i))),
                            on_finish: Some(EventHandler::new(move |_| tour_open.set(false))),
                            steps: vec![
                                TourStep::new(
                                    "s1",
                                    "Liquid Glass Material Tuner",
                                    "Open the Sliders icon in the Top Bar to adjust backdrop blur, window transparency, and UI density live.",
                                )
                                .with_icon(IconName::Sliders)
                                .with_badge("Step 1"),
                                TourStep::new(
                                    "s2",
                                    "Windows & Android Auto Accent",
                                    "Enable Auto System Accent to mirror your OS theme color with automatic text contrast protection.",
                                )
                                .with_icon(IconName::Palette)
                                .with_badge("Step 2"),
                                TourStep::new(
                                    "s3",
                                    "2D Free-Transform & Curve Studio",
                                    "Rotate from corners, skew along edges, relocate pivots stationarily, and sculpt 2D keyframe curves.",
                                )
                                .with_icon(IconName::Sparkles)
                                .with_badge("Step 3"),
                            ],
                        }
                    }
                }

                crate::pages::undo_macro_demo::UndoAndMacroDemoSection {}
            }

            CommandPalette {
                is_open: palette_open(),
                on_close: move |_| palette_open.set(false),
                items: vec![
                    CommandPaletteItem::new("Build Release", "Build Release Binary")
                        .with_group("Workspace")
                        .with_subtitle("Compile optimized cross-platform target")
                        .with_icon(IconName::Rocket)
                        .with_shortcut("Ctrl+B"),
                    CommandPaletteItem::new("Run Test Suite", "Run Workspace Tests")
                        .with_group("Workspace")
                        .with_subtitle("Execute unit, SSR, and hygiene checks")
                        .with_icon(IconName::Terminal)
                        .with_shortcut("Ctrl+T"),
                    CommandPaletteItem::new("Export Tokens", "Export Theme CSS Variables")
                        .with_group("Design System")
                        .with_icon(IconName::Palette),
                ],
                on_select: move |id| ctx_result.set(format!("Executed: {id}")),
            }

            ContentDialog {
                is_open: dialog_open(),
                on_close: move |_| dialog_open.set(false),
                on_dismiss: Some(EventHandler::new(move |_| dialog_open.set(false))),
                icon: Some(IconName::Rocket),
                title: "Publish Crate Release?".to_string(),
                description: Some("This tags v0.2.0 for Desktop, Web, and Mobile targets.".to_string()),
                primary_button_text: Some("Publish v0.2.0".to_string()),
                secondary_button_text: Some("Save Draft".to_string()),
                on_primary_click: Some(EventHandler::new(move |_| dialog_open.set(false))),
                on_secondary_click: Some(EventHandler::new(move |_| dialog_open.set(false))),
                "All workspace verification suites passed with zero compiler warnings."
            }
        }
    }
}
