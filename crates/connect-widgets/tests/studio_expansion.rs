use connect_widgets::{
    build_area_chart_geometry, build_motion_path_svg, build_node_wire_path, compute_donut_arcs,
    compute_minimap_lens, compute_ruler_ticks, compute_virtual_window, detect_system_theme_mode,
    embedded_stylesheet, items_intersecting_marquee, move_kanban_card, normalize_marquee_rect,
    relocate_dock_tab, AppMenuBar, AppMenuEntry, AppTopMenu, AudioWaveformScrubber, BadgeSeverity,
    BarChart, CanvasItem, ChartPoint, ColorReadoutMode, ConnectThemeProvider, DockPanelTab,
    DockZone, DockableWorkspace, DonutChart, DonutSlice, GradientBarEditor, GradientKind,
    GradientSpec, GraphEdge, GraphNode, GraphPort, HsvColorPicker, HsvaColor, IconName,
    InteractiveCanvas, KanbanBoard, KanbanCard, KanbanColumn, LineAreaChart, LogConsoleViewer,
    MotionPathPoint, NodeGraphEditor, OnionSkinRangeBar, StatusSegment, StatusSeverity,
    StudioStatusBar, ThemePreference, VirtualLogEntry,
};
use dioxus::prelude::*;

#[test]
fn converts_hsva_gradients_and_auto_theme_preferences() {
    let sky = HsvaColor::from_hex("#38bdf8", 0.8);
    assert_eq!(sky.to_hex(), "#38bdf8");
    assert!(sky.format_mode(ColorReadoutMode::Rgba).starts_with("rgba(56, 189, 248, 0.80)"));
    assert!(sky.format_mode(ColorReadoutMode::Hsla).starts_with("hsla("));

    let mut grad = GradientSpec::default();
    assert!(grad.to_css_background().starts_with("linear-gradient(135deg,"));
    grad.kind = GradientKind::Radial;
    assert!(grad.to_css_background().starts_with("radial-gradient(circle,"));
    let mid_hex = grad.sample_hex_at(26.0);
    assert_eq!(mid_hex.len(), 7);
    assert!(mid_hex.starts_with('#'));

    assert_eq!(ThemePreference::from_id("auto"), ThemePreference::Auto);
    let _ = detect_system_theme_mode();
}

#[test]
fn computes_marquee_rulers_motion_path_minimap_and_node_wires() {
    let items = vec![
        CanvasItem::new("a", "Hero", 40.0, 40.0, 80.0, 60.0).with_flip(true, false),
        CanvasItem::new("b", "Banner", 260.0, 180.0, 100.0, 50.0),
    ];
    assert!(items[0].css_transform().contains("scale(-1, 1)"));

    let mrect = normalize_marquee_rect(150.0, 120.0, 20.0, 20.0);
    let hits = items_intersecting_marquee(&items, mrect);
    assert_eq!(hits, vec!["a".to_string()]);

    let ticks = compute_ruler_ticks(200.0, 100.0);
    assert!(!ticks.is_empty());
    assert_eq!(ticks[0].1, Some(0));

    let path_svg = build_motion_path_svg(&[
        MotionPathPoint::new(10.0, 20.0, 15.0, 0.0),
        MotionPathPoint::new(110.0, 80.0, 15.0, 0.0),
    ]);
    assert!(path_svg.starts_with("M 10.0 20.0 C "));

    let (lx, ly, lw, lh) = compute_minimap_lens(560.0, 315.0, 0.0, 0.0, 2.0, 140.0, 80.0);
    assert!(lw > 0.0 && lh > 0.0 && lx >= 0.0 && ly >= 0.0);

    let wire = build_node_wire_path(186.0, 60.0, 320.0, 120.0);
    assert!(wire.contains(" C "));
}

#[test]
fn computes_docking_charts_virtual_window_and_kanban_moves() {
    let tabs = vec![
        DockPanelTab::new("t1", "Tree", DockZone::Left, "Hierarchy"),
        DockPanelTab::new("t2", "Stage", DockZone::Center, "Canvas"),
    ];
    let moved = relocate_dock_tab(&tabs, "t1", DockZone::Floating);
    assert_eq!(moved.iter().find(|t| t.id == "t1").unwrap().zone, DockZone::Floating);

    let (line, area, pts) = build_area_chart_geometry(
        &[ChartPoint::new("A", 10.0), ChartPoint::new("B", 30.0)],
        200.0,
        100.0,
        10.0,
        10.0,
    );
    assert!(line.starts_with("M "));
    assert!(area.ends_with(" Z"));
    assert_eq!(pts.len(), 2);

    let arcs = compute_donut_arcs(
        &[
            DonutSlice::new("One", 25.0, "#38bdf8"),
            DonutSlice::new("Two", 75.0, "#10b981"),
        ],
        50.0,
    );
    assert!((arcs[0].3 - 25.0).abs() < 1e-6);
    assert!((arcs[1].3 - 75.0).abs() < 1e-6);

    let (start, end, top_px, bottom_px) = compute_virtual_window(2800.0, 280.0, 28.0, 10_000, 4);
    assert_eq!(start, 96);
    assert_eq!(end, 114);
    assert!(top_px > 0.0 && bottom_px > 0.0);

    let cols = vec![
        KanbanColumn::new(
            "todo",
            "Todo",
            "#38bdf8",
            vec![KanbanCard::new("c1", "Task", "UI", BadgeSeverity::Accent, "Sarah")],
        ),
        KanbanColumn::new("done", "Done", "#10b981", vec![]),
    ];
    let next_cols = move_kanban_card(&cols, "c1", "done", None);
    assert!(next_cols[0].cards.is_empty());
    assert_eq!(next_cols[1].cards.len(), 1);
}

#[component]
fn ExpansionProbe() -> Element {
    let logs: Vec<VirtualLogEntry> = (0..1_000)
        .map(|i| VirtualLogEntry::new(i, "00:00:01", StatusSeverity::Informational, "core", "ok"))
        .collect();

    rsx! {
        ConnectThemeProvider {
            default_auto_mode: true,
            default_auto_accent: true,
            HsvColorPicker {}
            GradientBarEditor {}
            AppMenuBar {
                brand_label: Some("Studio".to_string()),
                menus: vec![AppTopMenu::new(
                    "file",
                    "File",
                    vec![AppMenuEntry::action("new", "New").with_icon(IconName::Plus)],
                )],
            }
            StudioStatusBar {
                left_segments: vec![StatusSegment::new("ready", "Ready").accent()],
                right_segments: vec![StatusSegment::new("fps", "60 FPS")],
            }
            DockableWorkspace {
                tabs: vec![
                    DockPanelTab::new("tree", "Hierarchy", DockZone::Left, "Tree"),
                    DockPanelTab::new("stage", "Stage", DockZone::Center, "Viewport"),
                ],
            }
            OnionSkinRangeBar {}
            InteractiveCanvas {
                items: vec![CanvasItem::new("sp", "Sprite", 40.0, 40.0, 90.0, 70.0)],
                show_rulers: true,
                show_minimap: true,
                motion_path: vec![
                    MotionPathPoint::new(40.0, 40.0, 20.0, 0.0),
                    MotionPathPoint::new(180.0, 120.0, 20.0, 0.0),
                ],
            }
            NodeGraphEditor {
                nodes: vec![
                    GraphNode::new("n1", "Oscillator", "#38bdf8", 20.0, 20.0)
                        .with_outputs(vec![GraphPort::new("out", "Wave", "f32")]),
                    GraphNode::new("n2", "Output", "#10b981", 260.0, 40.0)
                        .with_inputs(vec![GraphPort::new("in", "Surface", "f32")]),
                ],
                edges: vec![GraphEdge::new("e1", "n1", "out", "n2", "in")],
            }
            LineAreaChart {
                title: Some("Throughput".to_string()),
                points: vec![ChartPoint::new("T1", 60.0), ChartPoint::new("T2", 62.0)],
            }
            BarChart {
                bars: vec![ChartPoint::new("Paint", 1.8)],
            }
            DonutChart {
                slices: vec![DonutSlice::new("Sprites", 60.0, "#38bdf8")],
            }
            AudioWaveformScrubber {
                peaks: vec![0.2, 0.7, 0.5, 0.9],
            }
            KanbanBoard {
                columns: vec![KanbanColumn::new(
                    "todo",
                    "Backlog",
                    "#38bdf8",
                    vec![KanbanCard::new("k1", "Ship v0.16", "Release", BadgeSeverity::Success, "Sarah")],
                )],
            }
            LogConsoleViewer { entries: logs }
        }
    }
}

#[test]
fn renders_all_studio_and_productivity_expansion_widgets() {
    let mut vdom = VirtualDom::new(ExpansionProbe);
    vdom.rebuild_in_place();
    let html = dioxus_ssr::render(&vdom);

    assert!(html.contains("data-cw-mode-pref=\"auto\""));
    assert!(html.contains("cw-hsv-sv-pad"));
    assert!(html.contains("cw-grad-bar"));
    assert!(html.contains("cw-menubar"));
    assert!(html.contains("cw-statusbar"));
    assert!(html.contains("cw-dock-workspace"));
    assert!(html.contains("cw-onion-bar"));
    assert!(html.contains("cw-canvas-ruler"));
    assert!(html.contains("cw-canvas-minimap"));
    assert!(html.contains("cw-motion-path-svg"));
    assert!(html.contains("cw-nodegraph-shell"));
    assert!(html.contains("Oscillator"));
    assert!(html.contains("cw-chart-svg"));
    assert!(html.contains("cw-barchart-bars"));
    assert!(html.contains("cw-donut-svg"));
    assert!(html.contains("cw-waveform-track"));
    assert!(html.contains("cw-kanban-board"));
    assert!(html.contains("1000 rows"));

    let css = embedded_stylesheet();
    assert!(css.contains(".cw-hsv-card"));
    assert!(css.contains(".cw-nodegraph-shell"));
    assert!(css.contains(".cw-dock-workspace"));
    assert!(css.contains(".cw-kanban-board"));
}
