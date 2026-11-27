use connect_widgets::{
    apply_canvas_resize, compute_local_pivot, compute_rotation_deg, embedded_stylesheet,
    snap_canvas_item_guides, CanvasBackdrop, CanvasGhost, CanvasHandle, CanvasItem,
    ConnectThemeProvider, InteractiveCanvas,
};
use dioxus::prelude::*;

#[test]
fn computes_canvas_resize_rotation_pivot_and_smart_guides() {
    // 8-way resize with minimum clamping and aspect lock
    let (nx, ny, nw, nh) = apply_canvas_resize(
        (100.0, 50.0, 200.0, 100.0),
        CanvasHandle::SouthEast,
        40.0,
        90.0,
        true,
        20.0,
    );
    assert!((nx - 100.0).abs() < 1e-6);
    assert!((ny - 50.0).abs() < 1e-6);
    assert!((nw - 240.0).abs() < 1e-6);
    assert!((nh - 120.0).abs() < 1e-6);

    // West handle clamps minimum width cleanly
    let (wx, _, ww, _) = apply_canvas_resize(
        (100.0, 50.0, 80.0, 60.0),
        CanvasHandle::West,
        200.0,
        0.0,
        false,
        24.0,
    );
    assert!((ww - 24.0).abs() < 1e-6);
    assert!((wx - 156.0).abs() < 1e-6);

    // Rotation angle & 15-deg snapping
    let deg = compute_rotation_deg(100.0, 100.0, 200.0, 100.0, true);
    assert!((deg - 90.0).abs() < 1e-6);

    // Local normalized pivot calculation
    let item = CanvasItem::new("a", "Sprite", 100.0, 100.0, 200.0, 100.0);
    let (px, py) = compute_local_pivot(&item, 150.0, 175.0);
    assert!((px - 0.25).abs() < 1e-6);
    assert!((py - 0.75).abs() < 1e-6);

    // Smart alignment guide snapping to stage center (300, 200)
    let (sx, sy, guides) =
        snap_canvas_item_guides("a", 197.0, 148.0, 200.0, 100.0, &[item], 600.0, 400.0, 6.0);
    assert!((sx - 200.0).abs() < 1e-6);
    assert!((sy - 150.0).abs() < 1e-6);
    assert_eq!(guides.len(), 2);
}

#[component]
fn CanvasProbe() -> Element {
    rsx! {
        ConnectThemeProvider {
            InteractiveCanvas {
                stage_width: 560.0,
                stage_height: 315.0,
                selected_id: Some("hero".to_string()),
                backdrop: CanvasBackdrop::Grid,
                items: vec![
                    CanvasItem::new("hero", "Hero Sprite", 120.0, 80.0, 140.0, 120.0)
                        .with_ghosts(vec![CanvasGhost::new(90.0, 80.0, 140.0, 120.0, "#f43f5e")]),
                ],
            }
        }
    }
}

#[test]
fn renders_interactive_canvas_gizmo_handles_and_ghosts() {
    let mut vdom = VirtualDom::new(CanvasProbe);
    vdom.rebuild_in_place();
    let html = dioxus_ssr::render(&vdom);
    assert!(html.contains("cw-canvas-stage"));
    assert!(html.contains("data-backdrop=\"grid\""));
    assert!(html.contains("Hero Sprite"));
    assert!(html.contains("cw-canvas-ghost"));
    assert!(html.contains("cw-gizmo-frame"));
    assert!(html.contains("Resize bottom-right"));
    assert!(html.contains("Rotate item"));
    assert!(html.contains("Pivot anchor point"));

    let css = embedded_stylesheet();
    assert!(css.contains(".cw-canvas-shell"));
    assert!(css.contains(".cw-gizmo-handle"));
}
