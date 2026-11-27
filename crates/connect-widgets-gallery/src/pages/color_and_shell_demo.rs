use connect_widgets::{
    use_connect_theme, AppMenuBar, AppMenuEntry, AppTopMenu, DockPanelTab, DockZone,
    DockableWorkspace, GradientBarEditor, GradientSpec, HsvColorPicker, HsvaColor, IconName,
    StatusSegment, StudioStatusBar,
};
use dioxus::prelude::*;

use crate::sample_card::ControlSampleCard;

#[component]
pub fn ColorStudioDemoSection() -> Element {
    let mut theme = use_connect_theme();
    let mut hsv = use_signal(|| HsvaColor::from_hex("#38bdf8", 0.92));
    let mut gradient = use_signal(GradientSpec::default);

    rsx! {
        ControlSampleCard {
            full_span: true,
            title: "HsvColorPicker & GradientBarEditor (Frosted Color Studio)".to_string(),
            description: "2D Saturation/Value color pad with Hue & checkerboard Alpha tracks, HEX/RGBA/HSLA readouts, recent swatches, plus an interactive Linear/Radial gradient bar with draggable stops and AngleDial.".to_string(),
            code: "HsvColorPicker { value: hsv(), on_change: Some(EventHandler::new(move |c| hsv.set(c))) }\nGradientBarEditor { value: gradient(), on_change: Some(EventHandler::new(move |g| gradient.set(g))) }".to_string(),
            div {
                class: "cw-grid-2 cw-w-full",
                HsvColorPicker {
                    value: hsv(),
                    on_change: Some(EventHandler::new(move |next: HsvaColor| {
                        hsv.set(next);
                        theme.set_custom_accent(next.to_hex());
                    })),
                }
                GradientBarEditor {
                    value: gradient(),
                    on_change: Some(EventHandler::new(move |next| gradient.set(next))),
                }
            }
        }
    }
}

#[component]
pub fn AppMenuStatusDemoCard() -> Element {
    let mut last_action = use_signal(|| "Ready".to_string());
    let mut snap_checked = use_signal(|| true);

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
                        AppMenuEntry::action("export:win", "Windows Desktop (.exe)"),
                        AppMenuEntry::action("export:apk", "Android Package (.apk)"),
                        AppMenuEntry::action("export:wasm", "WebAssembly Bundle"),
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
                AppMenuEntry::action("edit:dup", "Duplicate Layer")
                    .with_icon(IconName::Copy)
                    .with_shortcut("Ctrl+D"),
            ],
        ),
        AppTopMenu::new(
            "view",
            "View",
            vec![
                AppMenuEntry::action("view:snap", "Snap to Smart Guides")
                    .with_checked(snap_checked())
                    .with_shortcut("Ctrl+;"),
                AppMenuEntry::action("view:zen", "Maximize Viewport")
                    .with_icon(IconName::Maximize)
                    .with_shortcut("F11"),
            ],
        ),
    ];

    rsx! {
        ControlSampleCard {
            full_span: true,
            title: "AppMenuBar & StudioStatusBar".to_string(),
            description: "Desktop-grade multi-level horizontal menu bar with hover-to-switch menus, nested flyout submenus, checkmarks, and a telemetry status strip.".to_string(),
            code: "AppMenuBar { brand_label: Some(\"Studio\".into()), menus, on_action: Some(EventHandler::new(handle_menu)) }\nStudioStatusBar { left_segments, right_segments }".to_string(),
            div {
                class: "cw-stack-md cw-w-full",
                AppMenuBar {
                    brand_label: Some("Studio".to_string()),
                    menus,
                    on_action: Some(EventHandler::new(move |act: String| {
                        if act == "view:snap" {
                            snap_checked.set(!snap_checked());
                        }
                        last_action.set(format!("Action: {act}"));
                    })),
                }
                StudioStatusBar {
                    left_segments: vec![
                        StatusSegment::new("state", last_action()).with_icon(IconName::CheckCircle).accent(),
                        StatusSegment::new("branch", format!("main · v{}", connect_widgets::CONNECT_WIDGETS_VERSION))
                            .with_icon(IconName::Code),
                    ],
                    right_segments: vec![
                        StatusSegment::new("xy", "X: 240  Y: 128"),
                        StatusSegment::new("zoom", "Zoom 100%"),
                        StatusSegment::new("fps", "60 FPS").with_icon(IconName::Sparkles),
                    ],
                    on_click_segment: Some(EventHandler::new(move |seg: String| {
                        last_action.set(format!("Clicked segment: {seg}"));
                    })),
                }
            }
        }
    }
}

#[component]
pub fn DockableWorkspaceDemoCard() -> Element {
    let mut tabs = use_signal(|| {
        vec![
            DockPanelTab::new(
                "scene-tree",
                "Hierarchy",
                DockZone::Left,
                "Scene node tree with visibility & lock toggles.",
            )
            .with_icon(IconName::FolderTree),
            DockPanelTab::new(
                "assets",
                "Assets",
                DockZone::Left,
                "Sprite sheets and audio clips ready for drag-drop.",
            )
            .with_icon(IconName::Layers),
            DockPanelTab::new(
                "viewport",
                "2D Stage",
                DockZone::Center,
                "Drag any tab header to reveal the 5-zone docking compass, or click the pop-out icon to float a panel.",
            )
            .with_icon(IconName::Sparkles),
            DockPanelTab::new(
                "inspector",
                "Inspector",
                DockZone::Right,
                "Live 2D transform, skew, and keyframe properties.",
            )
            .with_icon(IconName::Sliders),
            DockPanelTab::new(
                "console",
                "Timeline & Output",
                DockZone::Bottom,
                "Multi-track motion keyframe lanes and build diagnostics.",
            )
            .with_icon(IconName::Terminal),
        ]
    });

    rsx! {
        ControlSampleCard {
            full_span: true,
            title: "DockableWorkspace (Drag-to-Dock Split Compass & Floating Detach)".to_string(),
            description: "Drag any panel tab onto the Left / Center / Right / Bottom / Float compass targets to rearrange the workspace, or detach tabs into draggable floating glass windows.".to_string(),
            code: "DockableWorkspace {\n    tabs: tabs(),\n    on_change: Some(EventHandler::new(move |next| tabs.set(next))),\n}".to_string(),
            DockableWorkspace {
                tabs: tabs(),
                on_change: Some(EventHandler::new(move |next| tabs.set(next))),
            }
        }
    }
}
