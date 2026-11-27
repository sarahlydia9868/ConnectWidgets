use connect_widgets::{
    BadgeSeverity, Button, ButtonVariant, Checkbox, ComboBox, DrawerShell, DrawerTab,
    FloatingPosition, FloatingWindow, IconName, InfoBadge, MinimizedWindowShelf, PipCorner,
    PipMiniPlayer, PivotTabs, ResizableWindow, SectionHeader, SelectOption, ShelfWindowItem,
    Slider, Sparkline, TabOption, TextArea, TextBox, WindowRect,
};
use dioxus::prelude::*;

use crate::sample_card::{ControlSampleCard, SampleGrid};

#[derive(Clone)]
struct TodoEntry {
    id: u64,
    text: String,
    done: bool,
}

#[component]
pub fn WindowsPage() -> Element {
    let mut studio_open = use_signal(|| false);
    let mut logs_open = use_signal(|| false);
    let mut floating_open = use_signal(|| false);
    let mut drawer_open = use_signal(|| false);
    let mut pip_open = use_signal(|| false);
    let mut inline_open = use_signal(|| true);
    let mut shelf_items: Signal<Vec<ShelfWindowItem>> = use_signal(Vec::new);

    let mut top_win = use_signal(|| "studio");
    let mut drawer_tab = use_signal(|| "appearance".to_string());
    let mut win_tab = use_signal(|| "tasks".to_string());
    let mut preset_mode = use_signal(|| "balanced".to_string());
    let mut blur_px = use_signal(|| 24.0_f64);
    let mut scratchpad = use_signal(|| {
        "Drag any window title bar, shade to a compact header, or drag edges and corners to resize."
            .to_string()
    });

    let mut new_task = use_signal(String::new);
    let mut todos = use_signal(|| {
        vec![
            TodoEntry { id: 1, text: "Verify 8-direction resize handles".into(), done: true },
            TodoEntry { id: 2, text: "Test ComboBox inside glass window".into(), done: false },
            TodoEntry { id: 3, text: "Inspect ultrawide 2-column gallery grid".into(), done: false },
        ]
    });

    let studio_z = if top_win() == "studio" { 62 } else { 52 };
    let logs_z = if top_win() == "logs" { 62 } else { 52 };
    let tasks_z = if top_win() == "tasks" { 62 } else { 52 };

    let studio_btn_lbl = if studio_open() {
        "Focus Studio ResizableWindow"
    } else {
        "Launch Studio ResizableWindow"
    };
    let logs_btn_lbl = if logs_open() {
        "Focus Telemetry ResizableWindow"
    } else {
        "Launch Second ResizableWindow"
    };
    let float_btn_lbl = if floating_open() {
        "Focus Tasks FloatingWindow"
    } else {
        "Open Tasks FloatingWindow"
    };

    let open_count = todos.read().iter().filter(|t| !t.done).count();

    rsx! {
        div {
            class: "cw-stack-lg cw-w-full",
            SectionHeader {
                title: "Windows & Desktop Shells".to_string(),
                subtitle: Some("Draggable translucent windows with Ghost Peek-Through Eye toggle, Edge Aero-Snap zones, Minimized Window Shelf dock, and multi-tab frosted drawers.".to_string()),
            }

            SampleGrid {
                ControlSampleCard {
                    full_span: true,
                    title: "ResizableWindow (8-Way Resize, Ghost Eye, Edge Aero-Snap & Shelf Dock)".to_string(),
                    description: "Drag edges/corners to resize, click the Eye button for Ghost see-through glass, drag to top/left/right viewport edges to Aero-Snap, or click Minimize to dock into the bottom MinimizedWindowShelf.".to_string(),
                    code: "ResizableWindow {\n    is_open: open(),\n    on_close: move |_| open.set(false),\n    on_minimize_to_shelf: move |_| dock_window(\"studio\"),\n    allow_ghost: true,\n    title: \"Studio Inspector\",\n    show_size_badge: true,\n    WindowBody {}\n}".to_string(),
                    div {
                        class: "cw-stack-md cw-w-full",
                        div {
                            class: "cw-row-wrap",
                            Button {
                                variant: ButtonVariant::Accent,
                                left_icon: Some(IconName::Maximize),
                                onclick: move |_| {
                                    shelf_items.write().retain(|w| w.id != "studio");
                                    studio_open.set(true);
                                    top_win.set("studio");
                                },
                                "{studio_btn_lbl}"
                            }
                            Button {
                                variant: ButtonVariant::Standard,
                                left_icon: Some(IconName::Terminal),
                                onclick: move |_| {
                                    shelf_items.write().retain(|w| w.id != "logs");
                                    logs_open.set(true);
                                    top_win.set("logs");
                                },
                                "{logs_btn_lbl}"
                            }
                            if !inline_open() {
                                Button {
                                    variant: ButtonVariant::Outline,
                                    onclick: move |_| inline_open.set(true),
                                    "Restore Inline Preview"
                                }
                            }
                        }

                        if inline_open() {
                            div {
                                style: "min-height:340px;padding:18px;border-radius:18px;border:1px dashed var(--cw-border-strong);background:var(--cw-bg-subtle);overflow:auto;position:relative;",
                                div {
                                    class: "cw-label-caps",
                                    style: "margin-bottom:12px;",
                                    "Interactive Inline Resizable Preview (Drag right/bottom edges or corner grip to resize)"
                                }
                                ResizableWindow {
                                    is_open: true,
                                    on_close: move |_| inline_open.set(false),
                                    inline_mode: true,
                                    maximizable: false,
                                    show_size_badge: true,
                                    icon: Some(IconName::AppWindow),
                                    title: "Inline Resizable Surface".to_string(),
                                    subtitle: Some("Resize inline surface or open ComboBox without clipping".to_string()),
                                    default_rect: WindowRect { x: 0.0, y: 0.0, width: 500.0, height: 270.0 },
                                    min_width: 300.0,
                                    min_height: 210.0,
                                    div {
                                        class: "cw-stack-md",
                                        ComboBox {
                                            label: Some("Render Profile".to_string()),
                                            options: vec![
                                                SelectOption::new("balanced", "Balanced Frosted Glass"),
                                                SelectOption::new("ultra", "Ultra Specular Acrylic"),
                                                SelectOption::new("minimal", "Low-Latency Compositor"),
                                            ],
                                            value: preset_mode(),
                                            on_change: move |v| preset_mode.set(v),
                                        }
                                        Slider {
                                            label: Some("Backdrop Blur Radius".to_string()),
                                            value_label: Some(format!("{}px", blur_px() as i32)),
                                            min: 8.0,
                                            max: 40.0,
                                            value: blur_px(),
                                            on_change: move |v| blur_px.set(v),
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                ControlSampleCard {
                    title: "FloatingWindow (Draggable Utility Window)".to_string(),
                    description: "Draggable frosted glass utility window with collapsible header and tabbed checklist.".to_string(),
                    code: "FloatingWindow {\n    is_open: open(),\n    on_close: move |_| open.set(false),\n    position: FloatingPosition::Right,\n    title: \"Tasks & Notes\",\n    ChecklistBody {}\n}".to_string(),
                    Button {
                        variant: ButtonVariant::Accent,
                        left_icon: Some(IconName::Check),
                        onclick: move |_| {
                            floating_open.set(true);
                            top_win.set("tasks");
                        },
                        "{float_btn_lbl}"
                    }
                }

                ControlSampleCard {
                    title: "DrawerShell (Multi-Tab Frosted Slide-Over)".to_string(),
                    description: "Slide-over glass panel with vertical navigation rail and active tab glow.".to_string(),
                    code: "DrawerShell {\n    is_open: drawer_open(),\n    on_close: move |_| drawer_open.set(false),\n    title: \"Preferences\",\n    tabs: tabs,\n    active_tab: tab(),\n    on_tab_change: move |t| tab.set(t),\n    DrawerBody {}\n}".to_string(),
                    Button {
                        variant: ButtonVariant::Standard,
                        left_icon: Some(IconName::PanelLeft),
                        onclick: move |_| drawer_open.set(true),
                        "Open Frosted Settings Drawer"
                    }
                    Button {
                        variant: ButtonVariant::Outline,
                        left_icon: Some(IconName::Film),
                        onclick: move |_| pip_open.set(true),
                        "Open Corner-Snap PiP"
                    }
                }
            }

            // Viewport-level floating windows & drawers (outside backdrop-filter cards)
            ResizableWindow {
                is_open: studio_open(),
                on_close: move |_| studio_open.set(false),
                on_focus: move |_| top_win.set("studio"),
                on_minimize_to_shelf: move |_| {
                    studio_open.set(false);
                    let mut list = shelf_items.write();
                    if !list.iter().any(|w| w.id == "studio") {
                        list.push(
                            ShelfWindowItem::new("studio", "Studio Inspector")
                                .with_icon(IconName::Sparkles),
                        );
                    }
                },
                z_index: studio_z,
                icon: Some(IconName::Sparkles),
                title: "Studio Inspector".to_string(),
                subtitle: Some("Drag to viewport edge for Aero-Snap or toggle Eye for Ghost glass".to_string()),
                show_size_badge: true,
                default_rect: WindowRect { x: 160.0, y: 100.0, width: 500.0, height: 380.0 },
                footer: Some(rsx! {
                    div {
                        class: "cw-row-between cw-text-xs cw-text-muted",
                        span { "Drag to top/left/right edge to Aero-Snap" }
                        InfoBadge { value: "Liquid Glass".to_string(), severity: BadgeSeverity::Accent }
                    }
                }),
                div {
                    class: "cw-stack-md",
                    ComboBox {
                        label: Some("Surface Preset".to_string()),
                        options: vec![
                            SelectOption::new("balanced", "Balanced Frosted Glass"),
                            SelectOption::new("ultra", "Deep Acrylic Blur"),
                            SelectOption::new("minimal", "Crisp Translucent Shell"),
                        ],
                        value: preset_mode(),
                        on_change: move |v| preset_mode.set(v),
                    }
                    Slider {
                        label: Some("Backdrop Blur".to_string()),
                        value_label: Some(format!("{}px", blur_px() as i32)),
                        min: 8.0,
                        max: 40.0,
                        value: blur_px(),
                        on_change: move |v| blur_px.set(v),
                    }
                    TextArea {
                        label: Some("Inspector Scratchpad".to_string()),
                        value: scratchpad(),
                        on_change: move |v| scratchpad.set(v),
                    }
                }
            }

            ResizableWindow {
                is_open: logs_open(),
                on_close: move |_| logs_open.set(false),
                on_focus: move |_| top_win.set("logs"),
                on_minimize_to_shelf: move |_| {
                    logs_open.set(false);
                    let mut list = shelf_items.write();
                    if !list.iter().any(|w| w.id == "logs") {
                        list.push(
                            ShelfWindowItem::new("logs", "Telemetry Stream")
                                .with_icon(IconName::Terminal),
                        );
                    }
                },
                z_index: logs_z,
                icon: Some(IconName::Terminal),
                title: "Telemetry Stream".to_string(),
                subtitle: Some("Click Eye icon for Ghost peek-through or Minimize to Shelf".to_string()),
                show_size_badge: true,
                default_rect: WindowRect { x: 420.0, y: 200.0, width: 440.0, height: 290.0 },
                div {
                    class: "cw-mono cw-text-xs cw-stack-xs cw-text-muted",
                    div { style: "color:var(--cw-status-success);", "[01:00:01] Dioxus VirtualDom initialized" }
                    div { "[01:00:04] Translucent Liquid Glass CSS mounted" }
                    div { "[01:00:08] Edge Aero-Snap & Ghost peek-through ready" }
                    div { class: "cw-text-accent", "[01:00:12] Listening for resize & dock gestures" }
                }
            }

            MinimizedWindowShelf {
                items: shelf_items(),
                on_restore: move |id: String| {
                    shelf_items.write().retain(|w| w.id != id);
                    if id == "studio" {
                        studio_open.set(true);
                        top_win.set("studio");
                    } else if id == "logs" {
                        logs_open.set(true);
                        top_win.set("logs");
                    }
                },
            }

            PipMiniPlayer {
                is_open: pip_open(),
                title: "Live Render Monitor".to_string(),
                default_corner: PipCorner::BottomRight,
                on_close: move |_| pip_open.set(false),
                div {
                    class: "cw-stack-xs",
                    span { class: "cw-text-xs cw-text-muted", "Drag & release to snap to nearest corner" }
                    Sparkline { data: vec![58.0, 60.0, 59.8, 61.2, 60.5, 62.0] }
                }
            }

            FloatingWindow {
                is_open: floating_open(),
                on_close: move |_| floating_open.set(false),
                on_focus: move |_| top_win.set("tasks"),
                z_index: tasks_z,
                position: FloatingPosition::Right,
                icon: Some(IconName::Check),
                title: "Workspace Tasks & Notes".to_string(),
                div {
                    class: "cw-stack-md",
                    PivotTabs {
                        tabs: vec![
                            TabOption::new("tasks", format!("Tasks ({open_count})")),
                            TabOption::new("notes", "Notes"),
                        ],
                        active_tab: win_tab(),
                        on_change: move |t| win_tab.set(t),
                    }

                    if win_tab() == "tasks" {
                        div {
                            class: "cw-row",
                            div {
                                class: "cw-flex-1",
                                TextBox {
                                    placeholder: "Add a quick task...".to_string(),
                                    value: new_task(),
                                    on_change: move |v| new_task.set(v),
                                }
                            }
                            Button {
                                variant: ButtonVariant::Accent,
                                left_icon: Some(IconName::Plus),
                                onclick: move |_| {
                                    let trimmed = new_task().trim().to_string();
                                    if !trimmed.is_empty() {
                                        let next_id = todos.read().len() as u64 + 10;
                                        todos.write().push(TodoEntry { id: next_id, text: trimmed, done: false });
                                        new_task.set(String::new());
                                    }
                                },
                                "Add"
                            }
                        }
                        div {
                            class: "cw-stack-xs",
                            for entry in todos.read().clone() {
                                {
                                    let eid = entry.id;
                                    rsx! {
                                        div {
                                            key: "{eid}",
                                            class: "cw-card",
                                            style: "border-radius:12px;padding:10px 14px;",
                                            Checkbox {
                                                checked: entry.done,
                                                label: Some(entry.text),
                                                on_change: move |next| {
                                                    if let Some(item) = todos.write().iter_mut().find(|x| x.id == eid) {
                                                        item.done = next;
                                                    }
                                                },
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        TextArea {
                            value: scratchpad(),
                            on_change: move |v| scratchpad.set(v),
                            placeholder: "Write quick session notes...".to_string(),
                        }
                    }
                }
            }

            DrawerShell {
                is_open: drawer_open(),
                on_close: move |_| drawer_open.set(false),
                on_dismiss: Some(EventHandler::new(move |_| drawer_open.set(false))),
                title: "Preferences".to_string(),
                tabs: vec![
                    DrawerTab::new("appearance", "Appearance").with_icon(IconName::Sparkles),
                    DrawerTab::new("windowing", "Windowing").with_icon(IconName::Sliders),
                ],
                active_tab: drawer_tab(),
                on_tab_change: move |t| drawer_tab.set(t),
                div {
                    class: "cw-stack-md",
                    SectionHeader {
                        title: if drawer_tab() == "appearance" {
                            "Appearance & Glass".to_string()
                        } else {
                            "Window Behavior".to_string()
                        },
                        subtitle: Some("Changes apply live across main surfaces and floating shells.".to_string()),
                    }
                    ComboBox {
                        label: Some("Glass Elevation Preset".to_string()),
                        options: vec![
                            SelectOption::new("balanced", "Balanced Frosted Glass"),
                            SelectOption::new("ultra", "High Saturation Acrylic"),
                            SelectOption::new("minimal", "Subtle Smoke Glass"),
                        ],
                        value: preset_mode(),
                        on_change: move |v| preset_mode.set(v),
                    }
                }
            }
        }
    }
}
