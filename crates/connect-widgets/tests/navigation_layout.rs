use connect_widgets::{
    compute_dock_item_scale, compute_relative_spot, compute_split_ratio, resolve_carousel_swipe,
    resolve_viewport_dimensions, toggle_dock_selection, wrap_carousel_index, Accordion,
    AccordionItem, AnimatedBackdrop, AnnouncementBar, AspectRatioBox, BackdropSettings,
    BackdropStyle, BentoGrid, BentoTile, BreadcrumbBar, BreadcrumbEntry, Card, Carousel,
    CarouselSlide, CommandAction, CommandBar, ConnectThemeProvider, DevicePreset, Divider,
    DockAppItem, DockEdge, Expander, FloatingDock, IconName, MouseEffect, NavGroup, NavItem,
    NavigationView, Pagination, Panel, PivotTabs, ResizableSplitPane, ResponsiveViewportFrame,
    SectionHeader, SegmentedControl, SplitDirection, SplitView, StepItem, Stepper, TabOption,
    TabView, TabViewItem, ToggleDock,
};
use dioxus::prelude::*;

#[component]
fn NavLayoutProbe() -> Element {
    rsx! {
        ConnectThemeProvider {
            NavigationView {
                brand_title: "ConnectWidgets".to_string(),
                groups: vec![NavGroup::new(
                    "main",
                    vec![NavItem::new("home", "All Controls").with_icon(IconName::Home).with_badge("10")],
                )],
                active_item_id: "home".to_string(),
                on_select_item: move |_| {},
                top_bar_slot: Some(rsx! {
                    BreadcrumbBar {
                        items: vec![
                            BreadcrumbEntry::new("root", "Workspace", true),
                            BreadcrumbEntry::new("nav", "Navigation", false),
                        ],
                    }
                }),
                SectionHeader {
                    title: "Navigation & Layout".to_string(),
                    subtitle: Some("Shells and surfaces".to_string()),
                }
                SegmentedControl {
                    options: vec![TabOption::new("day", "Day"), TabOption::new("week", "Week")],
                    value: "week".to_string(),
                    on_change: move |_| {},
                }
                PivotTabs {
                    tabs: vec![TabOption::new("overview", "Overview")],
                    active_tab: "overview".to_string(),
                    on_change: move |_| {},
                }
                TabView {
                    tabs: vec![TabViewItem::new("t1", "main.rs").with_icon(IconName::FileCode)],
                    active_tab_id: "t1".to_string(),
                    on_select_tab: move |_| {},
                    span { "Buffer Ready" }
                }
                CommandBar {
                    primary_commands: vec![CommandAction::new("new", "New Item").with_icon(IconName::Plus)],
                    secondary_commands: vec![CommandAction::new("prefs", "Preferences")],
                    on_command: move |_| {},
                }
                Pagination { page: 3, total_pages: 10, on_page_change: move |_| {} }
                Panel { "Elevated Panel" }
                Card { active: true, "Selected Card" }
                Divider { label: Some("Section Break".to_string()) }
                Expander {
                    title: "Surface Elevation".to_string(),
                    default_expanded: true,
                    "Expanded body"
                }
                Accordion {
                    items: vec![AccordionItem::new("sec", "Transport Security", "TLS 1.3 enabled")],
                    default_open_id: Some("sec".to_string()),
                }
                SplitView {
                    pane_open: true,
                    pane: rsx! { div { "Explorer Pane" } },
                    div { "Main Pane" }
                }
                Stepper {
                    current_step: 1,
                    steps: vec![
                        StepItem::new("s1", "Configure").with_description("Choose features"),
                        StepItem::new("s2", "Package").with_description("Embed stylesheet"),
                    ],
                }
                ResizableSplitPane {
                    direction: SplitDirection::Horizontal,
                    default_ratio: 0.4,
                    first: rsx! { div { "Draggable Left" } },
                    second: rsx! { div { "Draggable Right" } },
                }
                Carousel {
                    slides: vec![CarouselSlide::new("s1", "Slide Alpha", "Hero deck", "#38bdf8")],
                }
                BentoGrid {
                    BentoTile {
                        col_span: 2,
                        title: "Bento Metric".to_string(),
                        div { "Bento Body" }
                    }
                }
                AnnouncementBar {
                    badge: Some("NEW".to_string()),
                    message: "Studio Ribbon Active".to_string(),
                }
                FloatingDock {
                    items: vec![
                        DockAppItem::new("home", "Home", IconName::Home),
                        DockAppItem::new("alerts", "Alerts", IconName::Bell).with_badge("3"),
                    ],
                    active_id: "home".to_string(),
                    on_select: move |_| {},
                }
                FloatingDock {
                    edge: Some(DockEdge::Right),
                    items: vec![
                        DockAppItem::new("code", "Code", IconName::Code),
                        DockAppItem::new("prefs", "Settings", IconName::Sliders)
                            .with_divider_before(),
                    ],
                    active_id: "code".to_string(),
                    on_select: move |_| {},
                }
                ToggleDock {
                    items: vec![
                        DockAppItem::new("snap", "Snap", IconName::Compass).with_shortcut("S"),
                        DockAppItem::new("guides", "Guides", IconName::Eye)
                            .with_divider_before(),
                    ],
                    selected_ids: vec!["snap".to_string(), "guides".to_string()],
                }
                ResponsiveViewportFrame {
                    default_preset: DevicePreset::Mobile,
                    AspectRatioBox { ratio: 1.5, "Viewport Child" }
                }
                AnimatedBackdrop {
                    settings: Some(BackdropSettings {
                        style: BackdropStyle::Aurora,
                        mouse_effect: MouseEffect::Ripples,
                        ..Default::default()
                    }),
                }
                AnimatedBackdrop {
                    settings: Some(BackdropSettings {
                        style: BackdropStyle::Constellation,
                        mouse_effect: MouseEffect::Sparkles,
                        ..Default::default()
                    }),
                }
            }
        }
    }
}

#[test]
fn clamps_resizable_split_ratio_within_bounds() {
    assert!((compute_split_ratio(250.0, 100.0, 500.0, 0.2, 0.8) - 0.3).abs() < 1e-6);
    assert!((compute_split_ratio(50.0, 100.0, 500.0, 0.2, 0.8) - 0.2).abs() < 1e-6);
    assert!((compute_split_ratio(900.0, 100.0, 500.0, 0.2, 0.8) - 0.8).abs() < 1e-6);
    let (sx, sy) = compute_relative_spot((480.0, 310.0), (300.0, 220.0));
    assert!((sx - 180.0).abs() < 1e-6);
    assert!((sy - 90.0).abs() < 1e-6);
}

#[test]
fn renders_navigation_and_layout_components() {
    let mut vdom = VirtualDom::new(NavLayoutProbe);
    vdom.rebuild_in_place();
    let html = dioxus_ssr::render(&vdom);
    assert!(html.contains("ConnectWidgets"));
    assert!(html.contains("All Controls"));
    assert!(html.contains("cw-seg-glider"));
    assert!(html.contains("cw-pivot-glider"));
    assert!(html.contains("cw-tabview-glider"));
    assert!(html.contains("cw-view-stage"));
    assert!(html.contains("cw-tab-stage"));
    assert!(html.contains("cw-tab-chip"));
    assert!(html.contains("Buffer Ready"));
    assert!(html.contains("Surface Elevation"));
    assert!(html.contains("Explorer Pane"));
    assert!(html.contains("Embed stylesheet"));
    assert!(html.contains("Draggable Left"));
    assert!(html.contains("Slide Alpha"));
    assert!(html.contains("Bento Metric"));
    assert!(html.contains("Studio Ribbon Active"));
    assert!(html.contains("cw-floating-dock"));
    assert!(html.contains("data-vertical=\"true\""));
    assert!(html.contains("data-edge=\"right\""));
    assert!(html.contains("cw-floating-dock-sep"));
    assert!(html.contains("Multi-select tool dock"));
    assert!(html.contains("Alerts"));
    assert_eq!(
        toggle_dock_selection(&["snap".to_string()], "guides"),
        vec!["snap".to_string(), "guides".to_string()]
    );
    assert_eq!(
        toggle_dock_selection(&["snap".to_string(), "guides".to_string()], "snap"),
        vec!["guides".to_string()]
    );
    assert_eq!(compute_dock_item_scale(2, Some(2)), (1.22, -7.0));
    assert_eq!(compute_dock_item_scale(1, Some(2)), (1.10, -3.0));
    assert_eq!(compute_dock_item_scale(5, None), (1.0, 0.0));
    assert_eq!(resolve_carousel_swipe(-60.0, 44.0), 1);
    assert_eq!(resolve_carousel_swipe(60.0, 44.0), -1);
    assert_eq!(resolve_carousel_swipe(20.0, 44.0), 0);
    assert_eq!(wrap_carousel_index(0, -1, 3), 2);
    assert_eq!(wrap_carousel_index(2, 1, 3), 0);
    assert_eq!(
        resolve_viewport_dimensions(DevicePreset::Mobile, false),
        Some((375, 420))
    );
    assert_eq!(
        resolve_viewport_dimensions(DevicePreset::Mobile, true),
        Some((420, 375))
    );
    assert_eq!(resolve_viewport_dimensions(DevicePreset::Desktop, false), None);
    assert!(html.contains("Responsive Breakpoint Simulator"));
    assert!(html.contains("Viewport Child"));
    assert!(html.contains("cw-backdrop-stage"));
    assert!(html.contains("data-ambient=\"true\""));
    assert!(html.contains("data-style=\"aurora\""));
    assert!(html.contains("data-mouse-effect=\"ripples\""));
    assert!(html.contains("data-style=\"constellation\""));
    assert!(html.contains("data-mouse-effect=\"sparkles\""));
}
