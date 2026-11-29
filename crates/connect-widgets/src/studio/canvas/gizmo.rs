use dioxus::prelude::*;

use super::model::CanvasHandle;
use crate::icons::IconName;
use crate::inputs::{ButtonVariant, ControlSize, IconButton};

const RESIZE_HANDLES: [(CanvasHandle, &str, f64, f64); 8] = [
    (CanvasHandle::NorthWest, "Resize top-left", 0.0, 0.0),
    (CanvasHandle::North, "Resize top", 50.0, 0.0),
    (CanvasHandle::NorthEast, "Resize top-right", 100.0, 0.0),
    (CanvasHandle::East, "Resize right", 100.0, 50.0),
    (CanvasHandle::SouthEast, "Resize bottom-right", 100.0, 100.0),
    (CanvasHandle::South, "Resize bottom", 50.0, 100.0),
    (CanvasHandle::SouthWest, "Resize bottom-left", 0.0, 100.0),
    (CanvasHandle::West, "Resize left", 0.0, 50.0),
];

const ROTATE_CORNERS: [(CanvasHandle, &str, &str); 4] = [
    (CanvasHandle::RotateNorthWest, "nw", "Rotate item top-left"),
    (CanvasHandle::RotateNorthEast, "ne", "Rotate item top-right"),
    (CanvasHandle::RotateSouthEast, "se", "Rotate item bottom-right"),
    (CanvasHandle::RotateSouthWest, "sw", "Rotate item bottom-left"),
];

const SKEW_EDGES: [(CanvasHandle, &str, &str); 4] = [
    (CanvasHandle::SkewNorth, "n", "Skew top edge"),
    (CanvasHandle::SkewEast, "e", "Skew right edge"),
    (CanvasHandle::SkewSouth, "s", "Skew bottom edge"),
    (CanvasHandle::SkewWest, "w", "Skew left edge"),
];

#[component]
pub(crate) fn TransformGizmoOverlay(
    allow_rotate: bool,
    allow_skew: bool,
    allow_pivot: bool,
    zoom: f64,
    pivot_x_pct: f64,
    pivot_y_pct: f64,
    skew_x_deg: f64,
    skew_y_deg: f64,
    on_begin_handle: EventHandler<(CanvasHandle, f64, f64)>,
    on_reset_pivot: EventHandler<()>,
) -> Element {
    let inv_z = (1.0 / zoom.max(0.25)).clamp(0.65, 2.2);
    let unskew_tf = format!(
        "skewY({:.2}deg) skewX({:.2}deg) translate(-50%, -50%) scale({inv_z:.3})",
        -skew_y_deg, -skew_x_deg
    );

    rsx! {
        div {
            class: "cw-gizmo-frame",
            if allow_rotate {
                for (rot_handle, corner_id, rot_lbl) in ROTATE_CORNERS {
                    span {
                        key: "{corner_id}",
                        aria_label: "{rot_lbl}",
                        title: "Drag outside corner to rotate (hold Shift to snap 15°)",
                        "data-corner": "{corner_id}",
                        class: "cw-gizmo-rot-corner",
                        style: "transform:scale({inv_z:.3});",
                        onmousedown: move |evt| {
                            evt.stop_propagation();
                            evt.prevent_default();
                            let c = evt.data().client_coordinates();
                            on_begin_handle.call((rot_handle, c.x, c.y));
                        },
                        ontouchstart: move |evt| {
                            if let Some(t) = evt.data().touches().first() {
                                evt.stop_propagation();
                                evt.prevent_default();
                                let c = t.client_coordinates();
                                on_begin_handle.call((rot_handle, c.x, c.y));
                            }
                        },
                    }
                }
            }

            if allow_skew {
                for (skew_handle, edge_id, skew_lbl) in SKEW_EDGES {
                    span {
                        key: "{edge_id}",
                        aria_label: "{skew_lbl}",
                        title: "Drag edge to skew (hold Shift to snap 5°)",
                        "data-edge": "{edge_id}",
                        class: "cw-gizmo-skew-edge",
                        onmousedown: move |evt| {
                            evt.stop_propagation();
                            evt.prevent_default();
                            let c = evt.data().client_coordinates();
                            on_begin_handle.call((skew_handle, c.x, c.y));
                        },
                        ontouchstart: move |evt| {
                            if let Some(t) = evt.data().touches().first() {
                                evt.stop_propagation();
                                evt.prevent_default();
                                let c = t.client_coordinates();
                                on_begin_handle.call((skew_handle, c.x, c.y));
                            }
                        },
                    }
                }
            }

            for (h_kind, h_lbl, hx, hy) in RESIZE_HANDLES {
                span {
                    key: "{h_lbl}",
                    aria_label: "{h_lbl}",
                    class: "cw-gizmo-handle",
                    style: "left:{hx:.0}%;top:{hy:.0}%;cursor:{h_kind.cursor()};transform:{unskew_tf};",
                    onmousedown: move |evt| {
                        evt.stop_propagation();
                        evt.prevent_default();
                        let c = evt.data().client_coordinates();
                        on_begin_handle.call((h_kind, c.x, c.y));
                    },
                    ontouchstart: move |evt| {
                        if let Some(t) = evt.data().touches().first() {
                            evt.stop_propagation();
                            evt.prevent_default();
                            let c = t.client_coordinates();
                            on_begin_handle.call((h_kind, c.x, c.y));
                        }
                    },
                }
            }

            if allow_pivot {
                span {
                    aria_label: "Pivot anchor point",
                    title: "Drag to move transform point (Shift to snap, double-click to center)",
                    class: "cw-gizmo-pivot",
                    style: "left:{pivot_x_pct:.1}%;top:{pivot_y_pct:.1}%;transform:{unskew_tf};",
                    onmousedown: move |evt| {
                        evt.stop_propagation();
                        evt.prevent_default();
                        let c = evt.data().client_coordinates();
                        on_begin_handle.call((CanvasHandle::Pivot, c.x, c.y));
                    },
                    ontouchstart: move |evt| {
                        if let Some(t) = evt.data().touches().first() {
                            evt.stop_propagation();
                            evt.prevent_default();
                            let c = t.client_coordinates();
                            on_begin_handle.call((CanvasHandle::Pivot, c.x, c.y));
                        }
                    },
                    ondoubleclick: move |evt| {
                        evt.stop_propagation();
                        evt.prevent_default();
                        on_reset_pivot.call(());
                    },
                }
            }
        }
    }
}

#[component]
pub(crate) fn CanvasZoomHud(
    zoom: f64,
    on_zoom_step: EventHandler<f64>,
    on_reset_view: EventHandler<()>,
) -> Element {
    rsx! {
        div {
            class: "cw-canvas-hud",
            onmousedown: move |evt| evt.stop_propagation(),
            ontouchstart: move |evt| evt.stop_propagation(),
            IconButton {
                size: ControlSize::Sm,
                variant: ButtonVariant::Subtle,
                label: "Zoom out".to_string(),
                icon: IconName::Minus,
                onclick: move |_| on_zoom_step.call(-0.15),
            }
            span {
                class: "cw-mono cw-text-xs cw-text-fg",
                style: "min-width:44px;text-align:center;font-weight:700;",
                "{(zoom * 100.0).round() as i32}%"
            }
            IconButton {
                size: ControlSize::Sm,
                variant: ButtonVariant::Subtle,
                label: "Zoom in".to_string(),
                icon: IconName::Plus,
                onclick: move |_| on_zoom_step.call(0.15),
            }
            IconButton {
                size: ControlSize::Sm,
                variant: ButtonVariant::Subtle,
                label: "Reset view".to_string(),
                icon: IconName::RotateCcw,
                onclick: move |_| on_reset_view.call(()),
            }
        }
    }
}
