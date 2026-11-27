use connect_widgets::{
    Accordion, AccordionItem, AnnouncementBar, BreadcrumbBar, BreadcrumbEntry, Button,
    ButtonVariant, CommandAction, CommandBar, ControlSize, Divider, Expander, GlassCard,
    GlassPanel, IconName, Pagination, PivotTabs, ResizableSplitPane, SectionHeader,
    SegmentedControl, SplitDirection, SplitView, StepItem, Stepper, TabOption, TabView,
    TabViewItem, ToggleSwitch,
};
use dioxus::prelude::*;

use crate::sample_card::{ControlSampleCard, SampleGrid};

#[component]
pub fn NavigationPage() -> Element {
    let mut seg = use_signal(|| "week".to_string());
    let mut pivot = use_signal(|| "overview".to_string());
    let mut slide_cls = use_signal(|| "cw-anim-slide-right");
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
    let mut last_cmd = use_signal(|| "Idle".to_string());

    let current_buf = tabs
        .read()
        .iter()
        .find(|t| t.id == active_tab())
        .map(|t| t.title.clone())
        .unwrap_or_else(|| "None".to_string());

    rsx! {
        div {
            class: "cw-stack-lg cw-w-full",
            SectionHeader {
                title: "Navigation".to_string(),
                subtitle: Some("Segmented controls, underline pivots, closable tab strips, breadcrumbs, command bars, and pagination.".to_string()),
            }

            AnnouncementBar {
                is_open: announce_open(),
                badge: Some("NEW".to_string()),
                message: "Liquid Glass Navigation supports desktop menu bars, announcement ribbons, and keyboard command bars.".to_string(),
                action_label: Some("Inspect".to_string()),
                on_action: Some(EventHandler::new(move |_| last_cmd.set("Announcement CTA".to_string()))),
                on_dismiss: Some(EventHandler::new(move |_| announce_open.set(false))),
            }

            SampleGrid {
                ControlSampleCard {
                    title: "SegmentedControl & PivotTabs".to_string(),
                    description: "Sliding frosted pill indicator bar and underline selector bar.".to_string(),
                    code: "SegmentedControl { options: opts, value: seg(), on_change: move |v| seg.set(v) }\nPivotTabs { tabs: tabs, active_tab: pivot(), on_change: move |v| pivot.set(v) }".to_string(),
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
                                slide_cls.set(if next_i >= prev_i {
                                    "cw-anim-slide-right"
                                } else {
                                    "cw-anim-slide-left"
                                });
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
                                slide_cls.set(if next_i >= prev_i {
                                    "cw-anim-slide-right"
                                } else {
                                    "cw-anim-slide-left"
                                });
                                pivot.set(next);
                            },
                        }
                        div {
                            key: "{seg()}-{pivot()}",
                            class: "cw-card {slide_cls()} cw-row-between cw-text-xs",
                            style: "border-radius:12px;padding:10px 14px;",
                            span { class: "cw-text-muted", "Active view range & section" }
                            span {
                                class: "cw-mono cw-text-accent",
                                style: "font-weight:700;",
                                "{seg()} / {pivot()}"
                            }
                        }
                    }
                }

                ControlSampleCard {
                    title: "TabView".to_string(),
                    description: "Document-style tab strip supporting dynamic tab creation and closure.".to_string(),
                    code: "TabView {\n    tabs: tabs(),\n    active_tab_id: active_tab(),\n    on_select_tab: move |id| active_tab.set(id),\n    on_close_tab: Some(EventHandler::new(close_tab)),\n    on_add_tab: Some(EventHandler::new(add_tab)),\n    BufferContent {}\n}".to_string(),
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
                        div {
                            class: "cw-mono cw-text-xs cw-text-muted",
                            "Active buffer: {current_buf}"
                        }
                    }
                }

                ControlSampleCard {
                    full_span: true,
                    title: "Stepper".to_string(),
                    description: "Multi-step workflow wizard bar with completed checkmarks, active accent ring, and horizontal or vertical orientation.".to_string(),
                    code: "Stepper {\n    steps: steps,\n    current_step: step_idx(),\n    vertical: step_vertical(),\n    on_step_click: Some(EventHandler::new(move |i| step_idx.set(i))),\n}".to_string(),
                    div {
                        class: "cw-stack-md cw-w-full",
                        Stepper {
                            vertical: step_vertical(),
                            current_step: step_idx(),
                            on_step_click: Some(EventHandler::new(move |idx| step_idx.set(idx))),
                            steps: vec![
                                StepItem::new("cfg", "Configure Target")
                                    .with_description("Select Cargo features"),
                                StepItem::new("lint", "Verify Hygiene")
                                    .with_description("Run zero-warning lints"),
                                StepItem::new("bundle", "Package Assets")
                                    .with_description("Embed frosted CSS"),
                                StepItem::new("ship", "Publish Crate")
                                    .with_description("Tag multi-platform build"),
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
                                    if step_idx() >= 3 { "Complete" } else { "Next Step" }
                                }
                            }
                            ToggleSwitch {
                                small: true,
                                checked: step_vertical(),
                                on_toggle: move |v| step_vertical.set(v),
                                on_label: Some("Vertical layout".to_string()),
                                off_label: Some("Horizontal layout".to_string()),
                            }
                        }
                    }
                }

                ControlSampleCard {
                    full_span: true,
                    title: "CommandBar, BreadcrumbBar & Pagination".to_string(),
                    description: "Primary frosted toolbar with overflow menu, hierarchical path trail, and page stepper.".to_string(),
                    code: "CommandBar { primary_commands: primary, secondary_commands: secondary, on_command: move |id| {} }\nPagination { page: page(), total_pages: 10, on_page_change: move |p| page.set(p) }".to_string(),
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
                                    last_cmd.set(format!("Navigated {id}"));
                                })),
                            }
                            span { class: "cw-mono cw-text-xs cw-text-muted", "{last_cmd}" }
                        }

                        CommandBar {
                            primary_commands: vec![
                                CommandAction::new("New Item", "New Item").with_icon(IconName::Plus),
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

                crate::pages::color_and_shell_demo::AppMenuStatusDemoCard {}
            }
        }
    }
}

#[component]
pub fn LayoutPage() -> Element {
    let mut pane_open = use_signal(|| true);
    let mut split_vert = use_signal(|| false);
    let mut selected_card = use_signal(|| "a");

    let split_btn_lbl = if pane_open() {
        "Hide Split Pane"
    } else {
        "Show Split Pane"
    };

    rsx! {
        div {
            class: "cw-stack-lg cw-w-full",
            SectionHeader {
                title: "Layout & Surfaces".to_string(),
                subtitle: Some("Tactile frosted glass panels, interactive cards, dividers, animated expanders, accordions, and split views.".to_string()),
            }

            SampleGrid {
                ControlSampleCard {
                    title: "GlassPanel & GlassCard".to_string(),
                    description: "Elevated frosted glass containers with hover lift and active accent border states.".to_string(),
                    code: "GlassPanel { \"Elevated Panel\" }\nGlassCard { interactive: true, active: selected, \"Interactive Card\" }".to_string(),
                    div {
                        class: "cw-stack-md cw-w-full",
                        GlassPanel {
                            style: "padding:16px;".to_string(),
                            span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "GlassPanel: " }
                            span { class: "cw-text-sm cw-text-muted", "Deep 28px backdrop blur with subtle top-edge specular luminance." }
                        }
                        div {
                            class: "cw-grid-2",
                            GlassCard {
                                interactive: true,
                                active: selected_card() == "a",
                                style: "padding:16px;".to_string(),
                                onclick: move |_| selected_card.set("a"),
                                div { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "Selected Card State" }
                                p { class: "cw-text-xs cw-text-muted", style: "margin-top:4px;", "Tinted accent glass + border glow" }
                            }
                            GlassCard {
                                interactive: true,
                                active: selected_card() == "b",
                                style: "padding:16px;".to_string(),
                                onclick: move |_| selected_card.set("b"),
                                div { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "Interactive Card" }
                                p { class: "cw-text-xs cw-text-muted", style: "margin-top:4px;", "Click to switch active elevation" }
                            }
                        }
                    }
                }

                ControlSampleCard {
                    title: "Expander & Accordion".to_string(),
                    description: "Smooth CSS grid-row height expansion with icon and subtitle slots.".to_string(),
                    code: "Expander {\n    title: \"Acrylic Surface Elevation\",\n    default_expanded: true,\n    \"Expanded content\"\n}".to_string(),
                    div {
                        class: "cw-stack-sm cw-w-full",
                        Expander {
                            title: "Acrylic Surface Elevation".to_string(),
                            subtitle: Some("Backdrop blur and border luminance settings".to_string()),
                            icon: Some(IconName::Sparkles),
                            default_expanded: true,
                            "Surfaces adapt automatically between dark and light theme modes via scoped CSS custom properties."
                        }
                        Accordion {
                            items: vec![
                                AccordionItem::new(
                                    "sec",
                                    "Transport Security",
                                    "Strict TLS 1.3 cipher suites enabled across all endpoints.",
                                )
                                .with_subtitle("Certificate pinning & TLS")
                                .with_icon(IconName::Shield),
                                AccordionItem::new(
                                    "lay",
                                    "Responsive Grid",
                                    "Fluid multi-column layout scaling from mobile portrait to 32:9 monitors.",
                                )
                                .with_subtitle("Ultrawide & portrait breakpoints")
                                .with_icon(IconName::Layers),
                            ],
                        }
                    }
                }

                ControlSampleCard {
                    full_span: true,
                    title: "SplitView & Divider".to_string(),
                    description: "Collapsible side pane container and labeled horizontal/vertical dividers.".to_string(),
                    code: "SplitView {\n    pane_open: pane_open(),\n    pane: rsx! { SidePane {} },\n    MainContent {}\n}".to_string(),
                    div {
                        class: "cw-stack-md cw-w-full",
                        div {
                            Button {
                                variant: ButtonVariant::Standard,
                                left_icon: Some(IconName::PanelLeft),
                                onclick: move |_| pane_open.set(!pane_open()),
                                "{split_btn_lbl}"
                            }
                        }
                        SplitView {
                            pane_open: pane_open(),
                            pane: rsx! {
                                div {
                                    class: "cw-stack-sm cw-text-xs",
                                    div { class: "cw-text-fg", style: "font-weight:700;", "Explorer Pane" }
                                    Divider {}
                                    GlassCard { style: "padding:10px;border-radius:12px;".to_string(), "Crate A" }
                                    GlassCard { style: "padding:10px;border-radius:12px;".to_string(), "Crate B" }
                                }
                            },
                            div {
                                class: "cw-stack-sm cw-text-sm cw-text-muted",
                                div { class: "cw-text-fg", style: "font-weight:700;", "Primary Content Region" }
                                p { "Toggle the left pane to observe smooth slide transitions." }
                                Divider { label: Some("Section Break".to_string()) }
                                p { "Use Divider with or without centered labels to separate content groups." }
                            }
                        }
                    }
                }

                ControlSampleCard {
                    full_span: true,
                    title: "ResizableSplitPane".to_string(),
                    description: "Drag the frosted divider handle with mouse or touch to resize panes, or double-click the splitter to reset ratio.".to_string(),
                    code: "ResizableSplitPane {\n    direction: SplitDirection::Horizontal,\n    default_ratio: 0.38,\n    first: rsx! { InspectorTree {} },\n    second: rsx! { LivePreview {} },\n}".to_string(),
                    div {
                        class: "cw-stack-md cw-w-full",
                        ToggleSwitch {
                            small: true,
                            checked: split_vert(),
                            on_toggle: move |v| split_vert.set(v),
                            on_label: Some("Vertical split (Top / Bottom)".to_string()),
                            off_label: Some("Horizontal split (Left / Right)".to_string()),
                        }
                        ResizableSplitPane {
                            direction: if split_vert() { SplitDirection::Vertical } else { SplitDirection::Horizontal },
                            default_ratio: 0.38,
                            min_height_px: 220,
                            first: rsx! {
                                div {
                                    class: "cw-stack-xs cw-text-xs",
                                    div { class: "cw-text-fg", style: "font-weight:700;", "Primary Pane" }
                                    p { class: "cw-text-muted", "Drag the divider bar to resize smoothly." }
                                }
                            },
                            second: rsx! {
                                div {
                                    class: "cw-stack-xs cw-text-xs",
                                    div { class: "cw-text-fg", style: "font-weight:700;", "Secondary Detail Canvas" }
                                    p { class: "cw-text-muted", "Double-click the center grip to snap back to 38%." }
                                }
                            },
                        }
                    }
                }

                crate::pages::layout_bento_demo::LayoutBentoDemoSection {}

                crate::pages::color_and_shell_demo::DockableWorkspaceDemoCard {}
            }
        }
    }
}
