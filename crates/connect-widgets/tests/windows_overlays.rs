use connect_widgets::{
    boundary_enabled_menu_index, clamp_context_menu_coords, compute_pie_wedge_path,
    compute_resized_rect, compute_snapped_rect, detect_window_snap_zone, embedded_stylesheet,
    filter_palette_items, filter_shortcut_groups, hit_test_pie_sector, nearest_pip_corner,
    push_history_branch, step_enabled_menu_index, step_history_cursor, Button, CommandPalette, CommandPaletteItem, ConnectThemeProvider, ContentDialog, ContextMenuArea,
    DrawerShell, DrawerTab, FloatingPosition, FloatingWindow, FlyoutMenuItem, HistoryEntry,
    IconName, MacroActionItem, MacroActionStrip, MenuFlyout, MinimizedWindowShelf, PieSliceItem,
    PipCorner, PipMiniPlayer, Popover, RadialPieMenu, ResizableWindow, ResizeDirection,
    ShelfWindowItem, ShortcutBinding, ShortcutGroup, ShortcutSheetModal, TeachingTip, Tooltip,
    TourSpotlightCard, TourStep, UndoHistoryPanel, WindowRect, WindowSnapZone,
};
use dioxus::prelude::*;

#[test]
fn computes_eight_way_resize_geometry_and_clamping() {
    let origin = WindowRect {
        x: 200.0,
        y: 140.0,
        width: 480.0,
        height: 320.0,
    };

    let se = compute_resized_rect(origin, ResizeDirection::Se, 120.0, 80.0, 300.0, 200.0, 1400.0, 900.0);
    assert_eq!(se.width, 600.0);
    assert_eq!(se.height, 400.0);
    assert_eq!(se.x, 200.0);
    assert_eq!(se.y, 140.0);

    // Northwest resize anchors bottom-right edge while clamping against min bounds
    let nw = compute_resized_rect(origin, ResizeDirection::Nw, -50.0, -40.0, 300.0, 200.0, 1400.0, 900.0);
    assert_eq!(nw.width, 530.0);
    assert_eq!(nw.height, 360.0);
    assert_eq!(nw.x, 150.0);
    assert_eq!(nw.y, 100.0);

    let clamped = compute_resized_rect(origin, ResizeDirection::Se, -400.0, -400.0, 300.0, 200.0, 1400.0, 900.0);
    assert_eq!(clamped.width, 300.0);
    assert_eq!(clamped.height, 200.0);
}

#[test]
fn filters_command_palette_and_clamps_context_menu_bounds() {
    let items = vec![
        CommandPaletteItem::new("build", "Build Release")
            .with_group("Workspace")
            .with_keywords(vec!["cargo".into(), "compile".into()]),
        CommandPaletteItem::new("theme", "Switch Theme Mode").with_group("Appearance"),
    ];
    let matched = filter_palette_items(&items, "compile");
    assert_eq!(matched.len(), 1);
    assert_eq!(matched[0].id, "build");

    let (cx, cy) = clamp_context_menu_coords(1250.0, 820.0, (1280.0, 840.0), 205.0, 140.0);
    assert!(cx <= 1280.0 - 205.0 - 12.0 + 0.01);
    assert!(cy <= 840.0 - 140.0 - 12.0 + 0.01);

    let flags = [true, false, true, false];
    assert_eq!(boundary_enabled_menu_index(&flags, false), Some(0));
    assert_eq!(boundary_enabled_menu_index(&flags, true), Some(2));
    assert_eq!(step_enabled_menu_index(&flags, Some(0), 1), Some(2));
    assert_eq!(step_enabled_menu_index(&flags, Some(2), 1), Some(0));
    assert_eq!(step_enabled_menu_index(&flags, Some(0), -1), Some(2));
    assert_eq!(step_enabled_menu_index(&[false, false], None, 1), None);
}

#[component]
fn WindowsOverlaysProbe() -> Element {
    rsx! {
        ConnectThemeProvider {
            ResizableWindow {
                is_open: true,
                on_close: move |_| {},
                title: "Studio Inspector".to_string(),
                subtitle: Some("8-way resizable window".to_string()),
                show_size_badge: true,
                default_rect: WindowRect {
                    x: 100.0,
                    y: 90.0,
                    width: 520.0,
                    height: 360.0,
                },
                div { "Resizable Pane Body" }
            }
            FloatingWindow {
                is_open: true,
                on_close: move |_| {},
                position: FloatingPosition::Right,
                title: "Workspace Tasks".to_string(),
                div { "Task List Body" }
            }
            ContentDialog {
                is_open: true,
                on_close: move |_| {},
                title: "Publish Release?".to_string(),
                primary_button_text: Some("Publish".to_string()),
                "All verification checks green."
            }
            DrawerShell {
                is_open: true,
                on_close: move |_| {},
                title: "Preferences".to_string(),
                tabs: vec![DrawerTab::new("general", "General").with_icon(IconName::Sliders)],
                active_tab: "general".to_string(),
                on_tab_change: move |_| {},
                div { "Drawer Body" }
            }
            Popover {
                label: "Open Popover".to_string(),
                div { "Popover Body" }
            }
            MenuFlyout {
                label: "Context Menu".to_string(),
                items: vec![
                    FlyoutMenuItem::new("edit", "Rename").with_shortcut("F2"),
                    FlyoutMenuItem::new("del", "Delete").danger_with_divider(),
                ],
                on_select: move |_| {},
            }
            Tooltip {
                text: "Instant tooltip".to_string(),
                Button { "Hover Target" }
            }
            TeachingTip {
                is_open: true,
                on_close: move |_| {},
                icon: Some(IconName::Lightbulb),
                title: "Pro Tip".to_string(),
                subtitle: "Cross-platform UI surfaces.".to_string(),
                action_label: Some("Acknowledge".to_string()),
            }
            CommandPalette {
                is_open: true,
                on_close: move |_| {},
                items: vec![
                    CommandPaletteItem::new("build", "Build Release")
                        .with_group("Workspace")
                        .with_shortcut("Ctrl+B"),
                ],
                on_select: move |_| {},
            }
            ContextMenuArea {
                items: vec![FlyoutMenuItem::new("inspect", "Inspect Surface")],
                on_select: move |_| {},
                div { "Right-Click Target" }
            }
        }
    }
}

#[component]
fn InlineWindowProbe() -> Element {
    rsx! {
        ConnectThemeProvider {
            ResizableWindow {
                is_open: true,
                inline_mode: true,
                maximizable: false,
                on_close: move |_| {},
                title: "Inline Surface".to_string(),
                subtitle: Some("Resize-only flow surface".to_string()),
                default_rect: WindowRect { x: 24.0, y: 18.0, width: 480.0, height: 260.0 },
                div { "Inline Body" }
            }
        }
    }
}

#[test]
fn inline_resizable_window_omits_drag_offset_and_north_west_handles() {
    let mut vdom = VirtualDom::new(InlineWindowProbe);
    vdom.rebuild_in_place();
    let html = dioxus_ssr::render(&vdom);
    assert!(html.contains("cw-window-header"));
    assert!(html.contains("cursor:default;"));
    assert!(!html.contains("left:24px;"));
    assert!(html.contains("Resize east"));
    assert!(html.contains("Resize south"));
    assert!(html.contains("Resize southeast"));
    assert!(!html.contains("Resize northwest"));
}

#[test]
fn renders_resizable_window_floating_window_dialogs_and_flyouts() {
    let mut vdom = VirtualDom::new(WindowsOverlaysProbe);
    vdom.rebuild_in_place();
    let html = dioxus_ssr::render(&vdom);
    assert!(html.contains("Studio Inspector"));
    assert!(html.contains("520 × 360"));
    assert!(html.contains("Resize southeast"));
    assert!(html.contains("Workspace Tasks"));
    assert!(html.contains("Publish Release?"));
    assert!(html.contains("Drawer Body"));
    assert!(html.contains("Pro Tip"));
    assert!(html.contains("Build Release"));
    assert!(html.contains("Right-Click Target"));
    assert!(html.contains("data-ghost=\"false\""));
    assert!(html.contains("Enable peek mode"));
    assert!(html.contains("data-cw-focus-trap=\"true\""));
}

#[test]
fn detects_aero_snap_zones_and_computes_snapped_rects() {
    assert_eq!(detect_window_snap_zone(500.0, 8.0, 1440.0), Some(WindowSnapZone::Maximize));
    assert_eq!(detect_window_snap_zone(12.0, 300.0, 1440.0), Some(WindowSnapZone::LeftHalf));
    assert_eq!(detect_window_snap_zone(1430.0, 300.0, 1440.0), Some(WindowSnapZone::RightHalf));
    assert_eq!(detect_window_snap_zone(600.0, 300.0, 1440.0), None);

    let left = compute_snapped_rect(WindowSnapZone::LeftHalf, 1280.0, 800.0);
    let right = compute_snapped_rect(WindowSnapZone::RightHalf, 1280.0, 800.0);
    let max = compute_snapped_rect(WindowSnapZone::Maximize, 1280.0, 800.0);
    assert_eq!(left.x, 16.0);
    assert!(right.x > left.x + left.width);
    assert!(max.width > left.width * 1.9);
    assert_eq!(max.height, 800.0 - 32.0);
}

#[component]
fn ShelfDockProbe() -> Element {
    rsx! {
        ConnectThemeProvider {
            MinimizedWindowShelf {
                items: vec![
                    ShelfWindowItem::new("studio", "Studio Inspector").with_icon(IconName::Sparkles),
                    ShelfWindowItem::new("logs", "Telemetry Stream").with_icon(IconName::Terminal),
                ],
                on_restore: move |_| {},
            }
            RadialPieMenu {
                is_open: true,
                center: (320.0, 240.0),
                slices: vec![
                    PieSliceItem::new("dup", "Duplicate").with_icon(IconName::Copy),
                    PieSliceItem::new("split", "Split").with_icon(IconName::Scissors),
                    PieSliceItem::new("del", "Delete").danger(),
                ],
                on_select: move |_| {},
                on_close: move |_| {},
            }
            ShortcutSheetModal {
                is_open: true,
                on_close: move |_| {},
                groups: vec![ShortcutGroup::new(
                    "Canvas",
                    vec![ShortcutBinding::new(vec!["Shift", "Drag"], "Snap Rotation 15°")],
                )],
            }
            TourSpotlightCard {
                steps: vec![TourStep::new("t1", "Welcome Tour", "Interactive workspace guide")],
            }
            PipMiniPlayer {
                is_open: true,
                title: "PiP Monitor".to_string(),
                on_close: move |_| {},
                div { "PiP Body" }
            }
            UndoHistoryPanel {
                entries: vec![HistoryEntry::new("h1", "Init Stage", "00:01", "+1 layer")],
                cursor: 0,
                on_jump: move |_| {},
            }
            MacroActionStrip {
                macros: vec![MacroActionItem::new("m1", "Pack Atlas", 4)],
                on_trigger: move |_| {},
            }
        }
    }
}

#[test]
fn renders_minimized_window_shelf_pills() {
    let mut vdom = VirtualDom::new(ShelfDockProbe);
    vdom.rebuild_in_place();
    let html = dioxus_ssr::render(&vdom);
    assert!(html.contains("Minimized windows dock"));
    assert!(html.contains("Restore Studio Inspector"));
    assert!(html.contains("Restore Telemetry Stream"));
    assert!(html.contains("Radial quick action menu"));
    assert!(html.contains("Duplicate"));

    let wedge = compute_pie_wedge_path(0, 6, 118.0, 118.0, 42.0, 108.0);
    assert!(wedge.starts_with("M "));
    assert!(wedge.ends_with(" Z"));
    assert_eq!(hit_test_pie_sector(0.0, 0.0, 6, 30.0), None);
    assert_eq!(hit_test_pie_sector(0.0, -80.0, 6, 30.0), Some(0));
    assert_eq!(hit_test_pie_sector(0.0, 80.0, 6, 30.0), Some(3));
    assert!(html.contains("Keyboard Shortcuts"));
    assert!(html.contains("Snap Rotation 15°"));
    assert!(html.contains("Welcome Tour"));
    assert!(html.contains("PiP Monitor"));
    assert_eq!(nearest_pip_corner(100.0, 80.0, 1280.0, 800.0), PipCorner::TopLeft);
    assert_eq!(nearest_pip_corner(1100.0, 720.0, 1280.0, 800.0), PipCorner::BottomRight);

    let groups = vec![
        ShortcutGroup::new("Shell", vec![ShortcutBinding::new(vec!["Ctrl", "K"], "Command Palette")]),
        ShortcutGroup::new("Canvas", vec![ShortcutBinding::new(vec!["Alt", "Drag"], "Symmetric Resize")]),
    ];
    let filtered = filter_shortcut_groups(&groups, "symmetric");
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].title, "Canvas");

    assert_eq!(step_history_cursor(4, 2, true), 1);
    assert_eq!(step_history_cursor(4, 2, false), 3);
    let base_hist = vec![
        HistoryEntry::new("1", "A", "t1", "d1"),
        HistoryEntry::new("2", "B", "t2", "d2"),
        HistoryEntry::new("3", "C", "t3", "d3"),
    ];
    let (branched, cur) =
        push_history_branch(&base_hist, 0, HistoryEntry::new("4", "D", "t4", "d4"));
    assert_eq!(branched.len(), 2);
    assert_eq!(cur, 1);
    assert!(html.contains("Undo / Time-Travel Stack"));
    assert!(html.contains("Pack Atlas"));
}

#[test]
fn preserves_floating_window_drag_opacity_and_backdrop_root_invariants() {
    let css = embedded_stylesheet();
    let drag_block_start = css
        .find(".cw-window[data-dragging=\"true\"]")
        .expect("window drag rule must exist in embedded stylesheet");
    let drag_rule_slice = &css[drag_block_start..];
    let drag_block_end = drag_rule_slice
        .find('}')
        .expect("closing brace for window drag rule");
    let drag_rule = &drag_rule_slice[..=drag_block_end];

    assert!(
        drag_rule.contains("opacity: 1;"),
        "dragging window rule must preserve opacity: 1, got: {drag_rule}"
    );
    assert!(
        drag_rule.contains("animation: none;"),
        "dragging window rule must cancel entrance animation opacity, got: {drag_rule}"
    );
    assert!(
        !drag_rule.contains("0.86"),
        "dragging window must never lower element opacity"
    );

    let ghost_block_start = css
        .find(".cw-window[data-ghost=\"true\"]")
        .expect("window ghost rule must exist in embedded stylesheet");
    let ghost_slice = &css[ghost_block_start..];
    let ghost_block_end = ghost_slice.find('}').expect("closing brace for ghost rule");
    let ghost_rule = &ghost_slice[..=ghost_block_end];
    assert!(
        !ghost_rule.contains("opacity:"),
        "ghost mode must adjust glass alpha variables rather than element opacity"
    );

    assert!(
        !css.contains("transition: opacity 0.18s ease, border-color"),
        ".cw-window must not transition element opacity"
    );

    let mut win_vdom = VirtualDom::new(WindowsOverlaysProbe);
    win_vdom.rebuild_in_place();
    let win_html = dioxus_ssr::render(&win_vdom);
    assert!(win_html.contains("data-dragging=\"false\""));

    let mut pip_vdom = VirtualDom::new(ShelfDockProbe);
    pip_vdom.rebuild_in_place();
    let pip_html = dioxus_ssr::render(&pip_vdom);
    assert!(pip_html.contains("cw-pip-window"));
    assert!(pip_html.contains("data-dragging=\"false\""));
    assert!(pip_html.contains("cw-radial-backdrop"));

    let wedge_start = css
        .find(".cw-radial-wedge {")
        .expect("radial wedge rule must exist in stylesheet");
    let wedge_slice = &css[wedge_start..];
    let wedge_end = wedge_slice.find('}').expect("closing brace for radial wedge");
    let wedge_rule = &wedge_slice[..=wedge_end];
    assert!(
        wedge_rule.contains("fill: var(--cw-radial-wedge-fill);"),
        "SVG pie wedge must use a valid SVG color token instead of a CSS gradient: {wedge_rule}"
    );
    assert!(
        !wedge_rule.contains("--cw-bg-flyout"),
        "SVG fill must never reference CSS linear-gradient --cw-bg-flyout"
    );

    let flyout_start = css.find(".cw-flyout {").expect("flyout rule must exist");
    let flyout_slice = &css[flyout_start..];
    let flyout_end = flyout_slice.find('}').expect("closing brace for flyout");
    let flyout_rule = &flyout_slice[..=flyout_end];
    assert!(flyout_rule.contains("background: var(--cw-bg-window);"));
}
