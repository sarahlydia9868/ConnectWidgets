use connect_widgets::{
    compute_resized_rect, Button, ConnectThemeProvider, ContentDialog, DrawerShell, DrawerTab,
    FloatingPosition, FloatingWindow, FlyoutMenuItem, IconName, MenuFlyout, Popover,
    ResizableWindow, ResizeDirection, TeachingTip, Tooltip, WindowRect,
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
                subtitle: "Cross-platform glass surfaces.".to_string(),
                action_label: Some("Acknowledge".to_string()),
            }
        }
    }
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
}
