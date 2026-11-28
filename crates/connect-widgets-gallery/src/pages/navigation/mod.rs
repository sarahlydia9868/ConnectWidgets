use connect_widgets::{
    AnnouncementBar, AppMenuBar, AppMenuEntry, AppTopMenu, BreadcrumbBar, BreadcrumbEntry, Button,
    ButtonVariant, CommandAction, CommandBar, ControlSize, DockAppItem, DockEdge, FloatingDock,
    IconName, Pagination, PivotTabs, SectionHeader, SegmentedControl, StatusSegment, StepItem,
    Stepper, StudioStatusBar, TabOption, TabView, TabViewItem, ToggleDock, ToggleSwitch,
};
use dioxus::prelude::*;

use crate::sample_card::{ControlSampleCard, SampleGrid};

#[component]
pub fn NavigationPage() -> Element {
    let mut seg = use_signal(|| "week".to_string());
    let mut pivot = use_signal(|| "overview".to_string());
    let mut tab_dir = use_signal(|| "right");
    let mut tabs = use_signal(|| {
        vec![
            TabViewItem::new("t1", "main.rs").with_icon(IconName::FileCode),
            TabViewItem::new("t2", "tokens.css").with_icon(IconName::FileCode),
        ]
    });
    let mut active_tab = use_signal(|| "t1".to_string());
    let mut next_tab_num = use_signal(|| 3_u32);
    let mut page = use_signal(|| 3_u32);
    let mut step_idx = use_signal(|| 1_usize);
    let mut step_vertical = use_signal(|| false);
    let mut announce_open = use_signal(|| true);
    let mut last_cmd = use_signal(|| "Ready".to_string());
    let mut snap_checked = use_signal(|| true);
    let mut dock_active = use_signal(|| "code".to_string());
    let mut dock_edge = use_signal(|| DockEdge::Bottom);
    let mut tool_selected = use_signal(|| vec!["snap".to_string(), "guides".to_string()]);
    let mut tool_vertical = use_signal(|| false);

    let current_buf = tabs
        .read()
        .iter()
        .find(|t| t.id == active_tab())
        .map(|t| t.title.clone())
        .unwrap_or_else(|| "None".to_string());

    let menus = vec![
        AppTopMenu::new(
            "file",
            "File",
            vec![
                AppMenuEntry::action("file:new", "New Project")
                    .with_icon(IconName::Plus)
                    .with_shortcut("Ctrl+N"),
                AppMenuEntry::action("file:open", "Open Workspace...")
                    .with_icon(IconName::Folder)
                    .with_shortcut("Ctrl+O"),
                AppMenuEntry::Submenu {
                    label: "Export Target".to_string(),
                    items: vec![
                        AppMenuEntry::action("export:win", "Windows (.exe)"),
                        AppMenuEntry::action("export:apk", "Android (.apk)"),
                        AppMenuEntry::action("export:wasm", "WebAssembly"),
                    ],
                },
                AppMenuEntry::Separator,
                AppMenuEntry::action("file:save", "Save All").with_shortcut("Ctrl+S"),
            ],
        ),
        AppTopMenu::new(
            "edit",
            "Edit",
            vec![
                AppMenuEntry::action("edit:undo", "Undo").with_shortcut("Ctrl+Z"),
                AppMenuEntry::action("edit:dup", "Duplicate")
                    .with_icon(IconName::Copy)
                    .with_shortcut("Ctrl+D"),
            ],
        ),
        AppTopMenu::new(
            "view",
            "View",
            vec![
                AppMenuEntry::action("view:snap", "Snap Guides")
                    .with_checked(snap_checked())
                    .with_shortcut("Ctrl+;"),
                AppMenuEntry::action("view:zen", "Maximize Viewport")
                    .with_icon(IconName::Maximize)
                    .with_shortcut("F11"),
            ],
        ),
    ];

    rsx! {
        div {
            class: "cw-stack-lg cw-w-full",
            SectionHeader { title: "Navigation".to_string() }

            AnnouncementBar {
                is_open: announce_open(),
                badge: Some("NEW".to_string()),
                message: "Desktop menu bars, status strips, and keyboard command bars.".to_string(),
                action_label: Some("Inspect".to_string()),
                on_action: Some(EventHandler::new(move |_| last_cmd.set("Announcement CTA".to_string()))),
                on_dismiss: Some(EventHandler::new(move |_| announce_open.set(false))),
            }

            SampleGrid {
                ControlSampleCard {
                    title: "SegmentedControl & PivotTabs".to_string(),
                    code: "SegmentedControl { options, value: seg(), on_change: move |v| seg.set(v) }\nPivotTabs { tabs, active_tab: pivot(), on_change: move |v| pivot.set(v) }".to_string(),
                    div {
                        class: "cw-stack-md cw-w-full",
                        SegmentedControl {
                            options: vec![
                                TabOption::new("day", "Day"),
                                TabOption::new("week", "Week"),
                                TabOption::new("month", "Month"),
                            ],
                            value: seg(),
                            on_change: move |next: String| {
                                let order = ["day", "week", "month"];
                                let prev_i = order.iter().position(|x| *x == seg()).unwrap_or(0);
                                let next_i = order.iter().position(|x| *x == next).unwrap_or(0);
                                tab_dir.set(if next_i >= prev_i { "right" } else { "left" });
                                seg.set(next);
                            },
                        }
                        PivotTabs {
                            tabs: vec![
                                TabOption::new("overview", "Overview"),
                                TabOption::new("metrics", "Metrics"),
                                TabOption::new("logs", "Audit Logs"),
                            ],
                            active_tab: pivot(),
                            on_change: move |next: String| {
                                let order = ["overview", "metrics", "logs"];
                                let prev_i = order.iter().position(|x| *x == pivot()).unwrap_or(0);
                                let next_i = order.iter().position(|x| *x == next).unwrap_or(0);
                                tab_dir.set(if next_i >= prev_i { "right" } else { "left" });
                                pivot.set(next);
                            },
                        }
                        div {
                            key: "{seg()}-{pivot()}",
                            "data-tab-dir": "{tab_dir()}",
                            class: "cw-card cw-tab-stage cw-row-between cw-text-xs",
                            style: "border-radius:12px;padding:10px 14px;",
                            span { class: "cw-text-muted", "Active view" }
                            span { class: "cw-mono cw-text-accent", style: "font-weight:700;", "{seg()} / {pivot()}" }
                        }
                    }
                }

                ControlSampleCard {
                    title: "TabView".to_string(),
                    code: "TabView {\n    tabs: tabs(),\n    active_tab_id: active_tab(),\n    on_select_tab: move |id| active_tab.set(id),\n    BufferContent {}\n}".to_string(),
                    TabView {
                        tabs: tabs(),
                        active_tab_id: active_tab(),
                        on_select_tab: move |id| active_tab.set(id),
                        on_close_tab: Some(EventHandler::new(move |id: String| {
                            tabs.write().retain(|t| t.id != id);
                            if active_tab() == id {
                                let first = tabs.read().first().map(|t| t.id.clone()).unwrap_or_default();
                                active_tab.set(first);
                            }
                        })),
                        on_add_tab: Some(EventHandler::new(move |_| {
                            let n = next_tab_num();
                            next_tab_num.set(n + 1);
                            let id = format!("t{n}");
                            tabs.write().push(
                                TabViewItem::new(id.clone(), format!("module_{n}.rs"))
                                    .with_icon(IconName::FileCode),
                            );
                            active_tab.set(id);
                        })),
                        div { class: "cw-mono cw-text-xs cw-text-muted", "Buffer: {current_buf}" }
                    }
                }

                ControlSampleCard {
                    full_span: true,
                    title: "AppMenuBar & StudioStatusBar".to_string(),
                    code: "AppMenuBar { brand_label: Some(\"Studio\".into()), menus }\nStudioStatusBar { left_segments, right_segments }".to_string(),
                    div {
                        class: "cw-stack-md cw-w-full",
                        AppMenuBar {
                            brand_label: Some("Studio".to_string()),
                            menus,
                            on_action: Some(EventHandler::new(move |act: String| {
                                if act == "view:snap" {
                                    snap_checked.set(!snap_checked());
                                }
                                last_cmd.set(act);
                            })),
                        }
                        StudioStatusBar {
                            left_segments: vec![
                                StatusSegment::new("state", last_cmd()).with_icon(IconName::CheckCircle).accent(),
                                StatusSegment::new("branch", format!("main · v{}", connect_widgets::CONNECT_WIDGETS_VERSION))
                                    .with_icon(IconName::Code),
                            ],
                            right_segments: vec![
                                StatusSegment::new("xy", "X: 240  Y: 128"),
                                StatusSegment::new("zoom", "100%"),
                                StatusSegment::new("fps", "60 FPS").with_icon(IconName::Sparkles),
                            ],
                            on_click_segment: Some(EventHandler::new(move |seg: String| {
                                last_cmd.set(seg);
                            })),
                        }
                    }
                }

                ControlSampleCard {
                    full_span: true,
                    title: "Stepper".to_string(),
                    code: "Stepper {\n    steps,\n    current_step: step_idx(),\n    vertical: step_vertical(),\n}".to_string(),
                    div {
                        class: "cw-stack-md cw-w-full",
                        Stepper {
                            vertical: step_vertical(),
                            current_step: step_idx(),
                            on_step_click: Some(EventHandler::new(move |idx| step_idx.set(idx))),
                            steps: vec![
                                StepItem::new("cfg", "Configure").with_description("Select features"),
                                StepItem::new("lint", "Verify").with_description("Run workspace checks"),
                                StepItem::new("bundle", "Package").with_description("Embed stylesheets"),
                                StepItem::new("ship", "Publish").with_description("Tag release"),
                            ],
                        }
                        div {
                            class: "cw-row-between",
                            div {
                                class: "cw-row",
                                Button {
                                    size: ControlSize::Sm,
                                    variant: ButtonVariant::Standard,
                                    disabled: step_idx() == 0,
                                    onclick: move |_| step_idx.set(step_idx().saturating_sub(1)),
                                    "Previous"
                                }
                                Button {
                                    size: ControlSize::Sm,
                                    variant: ButtonVariant::Accent,
                                    disabled: step_idx() >= 4,
                                    onclick: move |_| step_idx.set((step_idx() + 1).min(4)),
                                    if step_idx() >= 3 { "Complete" } else { "Next" }
                                }
                            }
                            ToggleSwitch {
                                small: true,
                                checked: step_vertical(),
                                on_toggle: move |v| step_vertical.set(v),
                                on_label: Some("Vertical".to_string()),
                                off_label: Some("Horizontal".to_string()),
                            }
                        }
                    }
                }

                ControlSampleCard {
                    full_span: true,
                    title: "CommandBar, BreadcrumbBar & Pagination".to_string(),
                    code: "CommandBar { primary_commands, secondary_commands, on_command: move |id| {} }\nPagination { page: page(), total_pages: 10, on_page_change: move |p| page.set(p) }".to_string(),
                    div {
                        class: "cw-stack-md cw-w-full",
                        div {
                            class: "cw-row-between",
                            BreadcrumbBar {
                                items: vec![
                                    BreadcrumbEntry::new("Workspace", "Workspace", true),
                                    BreadcrumbEntry::new("Crates", "Crates", true),
                                    BreadcrumbEntry::new("ui", "connect-widgets", false),
                                ],
                                on_navigate: Some(EventHandler::new(move |id: String| {
                                    last_cmd.set(id);
                                })),
                            }
                            span { class: "cw-mono cw-text-xs cw-text-muted", "{last_cmd}" }
                        }

                        CommandBar {
                            primary_commands: vec![
                                CommandAction::new("New", "New").with_icon(IconName::Plus),
                                CommandAction::new("Refresh", "Refresh").with_icon(IconName::RotateCcw),
                                CommandAction::new("Duplicate", "Duplicate").with_icon(IconName::Copy),
                            ],
                            secondary_commands: vec![
                                CommandAction::new("Open Folder", "Open Folder").with_icon(IconName::Folder),
                                CommandAction::new("Preferences", "Preferences").with_icon(IconName::Sliders),
                            ],
                            on_command: move |cmd| last_cmd.set(cmd),
                        }

                        Pagination {
                            page: page(),
                            total_pages: 10,
                            on_page_change: move |p| page.set(p),
                        }
                    }
                }

                ControlSampleCard {
                    full_span: true,
                    title: "FloatingDock".to_string(),
                    code: "FloatingDock {\n    edge: Some(dock_edge()),\n    items,\n    active_id: dock_active(),\n    on_select: move |id| dock_active.set(id),\n}".to_string(),
                    div {
                        class: "cw-stack-md cw-w-full",
                        div {
                            style: "display:flex;justify-content:center;align-items:center;min-height:96px;padding:18px 0 8px;width:100%;",
                            FloatingDock {
                                edge: Some(dock_edge()),
                                items: vec![
                                    DockAppItem::new("home", "Home", IconName::Home),
                                    DockAppItem::new("files", "Explorer", IconName::Folder),
                                    DockAppItem::new("code", "Editor", IconName::Code),
                                    DockAppItem::new("canvas", "Studio", IconName::Sparkles),
                                    DockAppItem::new("alerts", "Inbox", IconName::Bell)
                                        .with_badge("4")
                                        .with_divider_before(),
                                    DockAppItem::new("prefs", "Settings", IconName::Sliders),
                                ],
                                active_id: dock_active(),
                                on_select: move |id| dock_active.set(id),
                            }
                        }
                        div {
                            class: "cw-row-between",
                            span { class: "cw-mono cw-text-xs cw-text-muted", "Active: {dock_active}" }
                            SegmentedControl {
                                options: vec![
                                    TabOption::new("bottom", "Bottom"),
                                    TabOption::new("left", "Left"),
                                    TabOption::new("right", "Right"),
                                    TabOption::new("top", "Top"),
                                ],
                                value: dock_edge().as_str().to_string(),
                                on_change: move |v: String| {
                                    let next = match v.as_str() {
                                        "left" => DockEdge::Left,
                                        "right" => DockEdge::Right,
                                        "top" => DockEdge::Top,
                                        _ => DockEdge::Bottom,
                                    };
                                    dock_edge.set(next);
                                },
                            }
                        }
                    }
                }

                ControlSampleCard {
                    full_span: true,
                    title: "ToggleDock".to_string(),
                    code: "ToggleDock {\n    vertical: tool_vertical(),\n    items,\n    selected_ids: tool_selected(),\n    on_change: Some(EventHandler::new(move |next| tool_selected.set(next))),\n}".to_string(),
                    div {
                        class: "cw-stack-md cw-w-full",
                        div {
                            style: "display:flex;justify-content:center;align-items:center;min-height:96px;padding:18px 0 8px;width:100%;",
                            ToggleDock {
                                vertical: tool_vertical(),
                                items: vec![
                                    DockAppItem::new("select", "Select", IconName::MousePointer).with_shortcut("V"),
                                    DockAppItem::new("layers", "Layers", IconName::Layers).with_shortcut("L"),
                                    DockAppItem::new("snap", "Snap", IconName::Compass)
                                        .with_shortcut("S")
                                        .with_divider_before(),
                                    DockAppItem::new("guides", "Guides", IconName::Eye).with_shortcut("G"),
                                    DockAppItem::new("onion", "Onion", IconName::Sparkles).with_shortcut("O"),
                                    DockAppItem::new("lock", "Lock", IconName::Lock)
                                        .with_shortcut("X")
                                        .with_divider_before(),
                                ],
                                selected_ids: tool_selected(),
                                on_change: Some(EventHandler::new(move |next| tool_selected.set(next))),
                            }
                        }
                        div {
                            class: "cw-row-between",
                            span {
                                class: "cw-mono cw-text-xs cw-text-muted",
                                if tool_selected().is_empty() {
                                    "Selected: None"
                                } else {
                                    "Selected: {tool_selected().join(\", \")}"
                                }
                            }
                            ToggleSwitch {
                                small: true,
                                checked: tool_vertical(),
                                on_toggle: move |v| tool_vertical.set(v),
                                on_label: Some("Vertical".to_string()),
                                off_label: Some("Horizontal".to_string()),
                            }
                        }
                    }
                }
            }
        }
    }
}
