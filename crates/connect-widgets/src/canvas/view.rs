use std::rc::Rc;

use dioxus::prelude::*;

use super::model::{
    apply_canvas_resize, compute_local_pivot, compute_rotation_deg, snap_canvas_item_guides,
    AlignmentGuide, CanvasBackdrop, CanvasHandle, CanvasItem, GuideAxis,
};
use crate::icons::IconName;
use crate::input::{ButtonVariant, ControlSize, IconButton};
use crate::timeline::track_color_rgb;

#[derive(Clone, Copy, PartialEq)]
enum StageDrag {
    Idle,
    Pan {
        start_cx: f64,
        start_cy: f64,
        orig_pan: (f64, f64),
    },
    Transform {
        item_idx: usize,
        handle: CanvasHandle,
        start_cx: f64,
        start_cy: f64,
        orig_rect: (f64, f64, f64, f64),
    },
}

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

#[component]
pub fn InteractiveCanvas(
    #[props(default = 560.0)] stage_width: f64,
    #[props(default = 315.0)] stage_height: f64,
    items: Vec<CanvasItem>,
    #[props(default)] selected_id: Option<String>,
    #[props(default = CanvasBackdrop::Checkerboard)] backdrop: CanvasBackdrop,
    #[props(default = 1.0)] zoom: f64,
    #[props(default = true)] snap_to_guides: bool,
    #[props(default = false)] lock_aspect_ratio: bool,
    #[props(default = true)] show_ghosts: bool,
    #[props(default = true)] allow_pan: bool,
    #[props(default = true)] allow_rotate: bool,
    #[props(default = true)] allow_pivot: bool,
    #[props(default = true)] show_hud: bool,
    #[props(default)] on_select: Option<EventHandler<Option<String>>>,
    #[props(default)] on_change_items: Option<EventHandler<Vec<CanvasItem>>>,
    #[props(default)] on_zoom_change: Option<EventHandler<f64>>,
    #[props(default)] style: String,
) -> Element {
    let safe_w = stage_width.max(120.0);
    let safe_h = stage_height.max(90.0);
    let clamped_zoom = zoom.clamp(0.4, 3.0);

    let mut stage_el: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let mut stage_origin: Signal<Option<(f64, f64)>> = use_signal(|| None);
    let mut drag = use_signal(|| StageDrag::Idle);
    let mut guides: Signal<Vec<AlignmentGuide>> = use_signal(Vec::new);
    let mut pan = use_signal(|| (0.0_f64, 0.0_f64));

    let mut prev_items_prop = use_signal(|| items.clone());
    let mut live_items = use_signal(|| items.clone());
    let mut prev_sel_prop = use_signal(|| selected_id.clone());
    let mut live_sel = use_signal(|| selected_id.clone());
    let mut prev_zoom_prop = use_signal(|| clamped_zoom);
    let mut live_zoom = use_signal(|| clamped_zoom);

    if *prev_items_prop.peek() != items {
        prev_items_prop.set(items.clone());
        live_items.set(items);
    }
    if *prev_sel_prop.peek() != selected_id {
        prev_sel_prop.set(selected_id.clone());
        live_sel.set(selected_id);
    }
    if (*prev_zoom_prop.peek() - clamped_zoom).abs() > 1e-4 {
        prev_zoom_prop.set(clamped_zoom);
        live_zoom.set(clamped_zoom);
    }

    let z = live_zoom();
    let (pan_x, pan_y) = pan();
    let active_drag = drag();
    let is_dragging = !matches!(active_drag, StageDrag::Idle);
    let is_panning = matches!(active_drag, StageDrag::Pan { .. });
    let shield_cursor = match active_drag {
        StageDrag::Idle => "",
        StageDrag::Pan { .. } => "grabbing",
        StageDrag::Transform { handle, .. } => handle.cursor(),
    };

    let current_items = live_items.read().clone();
    let active_sel = live_sel();
    let active_guides = guides.read().clone();

    rsx! {
        if is_dragging {
            div {
                style: "position:fixed;inset:0;z-index:9999;cursor:{shield_cursor};user-select:none;touch-action:none;",
                onmousemove: move |evt| {
                    if evt.data().held_buttons().is_empty() {
                        drag.set(StageDrag::Idle);
                        guides.set(Vec::new());
                        return;
                    }
                    let coords = evt.data().client_coordinates();
                    let shift = evt.modifiers().shift();
                    let cur_z = live_zoom().max(0.2);

                    match drag() {
                        StageDrag::Idle => {}
                        StageDrag::Pan {
                            start_cx,
                            start_cy,
                            orig_pan,
                        } => {
                            pan.set((
                                orig_pan.0 + (coords.x - start_cx),
                                orig_pan.1 + (coords.y - start_cy),
                            ));
                        }
                        StageDrag::Transform {
                            item_idx,
                            handle,
                            start_cx,
                            start_cy,
                            orig_rect,
                        } => {
                            let dx = (coords.x - start_cx) / cur_z;
                            let dy = (coords.y - start_cy) / cur_z;
                            let mut snapshot = live_items.read().clone();
                            let Some(cur_item) = snapshot.get(item_idx).cloned() else {
                                return;
                            };

                            match handle {
                                CanvasHandle::Move => {
                                    let raw_x = orig_rect.0 + dx;
                                    let raw_y = orig_rect.1 + dy;
                                    let (nx, ny, next_guides) = if snap_to_guides {
                                        snap_canvas_item_guides(
                                            &cur_item.id,
                                            raw_x,
                                            raw_y,
                                            cur_item.width,
                                            cur_item.height,
                                            &snapshot,
                                            safe_w,
                                            safe_h,
                                            6.0,
                                        )
                                    } else {
                                        (raw_x, raw_y, Vec::new())
                                    };
                                    snapshot[item_idx].x = nx;
                                    snapshot[item_idx].y = ny;
                                    guides.set(next_guides);
                                }
                                CanvasHandle::Rotate => {
                                    if let Some((ox, oy)) = stage_origin() {
                                        let px = (coords.x - ox) / cur_z;
                                        let py = (coords.y - oy) / cur_z;
                                        let (piv_x, piv_y) = cur_item.pivot_stage_coords();
                                        snapshot[item_idx].rotation_deg =
                                            compute_rotation_deg(piv_x, piv_y, px, py, shift);
                                    }
                                }
                                CanvasHandle::Pivot => {
                                    if let Some((ox, oy)) = stage_origin() {
                                        let px = (coords.x - ox) / cur_z;
                                        let py = (coords.y - oy) / cur_z;
                                        let (npx, npy) = compute_local_pivot(&cur_item, px, py);
                                        snapshot[item_idx].pivot_x = npx;
                                        snapshot[item_idx].pivot_y = npy;
                                    }
                                }
                                _ => {
                                    let (nx, ny, nw, nh) = apply_canvas_resize(
                                        orig_rect,
                                        handle,
                                        dx,
                                        dy,
                                        lock_aspect_ratio || shift,
                                        20.0,
                                    );
                                    snapshot[item_idx].x = nx;
                                    snapshot[item_idx].y = ny;
                                    snapshot[item_idx].width = nw;
                                    snapshot[item_idx].height = nh;
                                }
                            }
                            live_items.set(snapshot.clone());
                            if let Some(cb) = &on_change_items {
                                cb.call(snapshot);
                            }
                        }
                    }
                },
                onmouseup: move |_| {
                    drag.set(StageDrag::Idle);
                    guides.set(Vec::new());
                },
            }
        }

        div {
            "data-panning": "{is_panning}",
            class: "cw-canvas-shell",
            style: "{style}",
            onmousedown: move |evt| {
                evt.prevent_default();
                live_sel.set(None);
                if let Some(cb) = &on_select {
                    cb.call(None);
                }
                if allow_pan {
                    let c = evt.data().client_coordinates();
                    drag.set(StageDrag::Pan {
                        start_cx: c.x,
                        start_cy: c.y,
                        orig_pan: pan(),
                    });
                }
            },

            div {
                "data-backdrop": "{backdrop.as_str()}",
                class: "cw-canvas-stage",
                style: "width:{safe_w:.1}px;height:{safe_h:.1}px;\
                        transform:translate({pan_x:.1}px,{pan_y:.1}px) scale({z:.3});",
                onmounted: move |evt| {
                    let rc = evt.data();
                    stage_el.set(Some(rc.clone()));
                    spawn(async move {
                        if let Ok(r) = rc.get_client_rect().await {
                            stage_origin.set(Some((r.origin.x, r.origin.y)));
                        }
                    });
                },

                for (gi, g) in active_guides.iter().enumerate() {
                    match g.axis {
                        GuideAxis::Vertical => rsx! {
                            div {
                                key: "gv-{gi}",
                                class: "cw-canvas-guide-v",
                                style: "left:{g.position:.1}px;",
                            }
                        },
                        GuideAxis::Horizontal => rsx! {
                            div {
                                key: "gh-{gi}",
                                class: "cw-canvas-guide-h",
                                style: "top:{g.position:.1}px;",
                            }
                        },
                    }
                }

                for (idx, item) in current_items.iter().enumerate() {
                    if item.visible {
                        {
                            let item_id = item.id.clone();
                            let sel_id_click = item.id.clone();
                            let is_selected = active_sel.as_deref() == Some(item.id.as_str());
                            let is_locked = item.locked;
                            let rgb = track_color_rgb(&item.color_hex);
                            let ix = item.x;
                            let iy = item.y;
                            let iw = item.width;
                            let ih = item.height;
                            let rot = item.rotation_deg;
                            let piv_x_pct = item.pivot_x * 100.0;
                            let piv_y_pct = item.pivot_y * 100.0;
                            let opac = item.opacity;
                            let lbl = item.label.clone();
                            let img_src = item.image_src.clone();
                            let ghosts = if show_ghosts { item.ghosts.clone() } else { Vec::new() };

                            rsx! {
                                for (gh_i, gh) in ghosts.iter().enumerate() {
                                    div {
                                        key: "gh-{item_id}-{gh_i}",
                                        class: "cw-canvas-ghost",
                                        style: "left:{gh.x:.1}px;top:{gh.y:.1}px;width:{gh.width:.1}px;height:{gh.height:.1}px;\
                                                color:{gh.tint_hex};opacity:{gh.opacity:.2};background:rgba({rgb},0.08);\
                                                transform:rotate({gh.rotation_deg:.1}deg);",
                                    }
                                }

                                div {
                                    key: "{item_id}",
                                    "data-selected": "{is_selected}",
                                    "data-locked": "{is_locked}",
                                    class: "cw-canvas-item",
                                    style: "left:{ix:.1}px;top:{iy:.1}px;width:{iw:.1}px;height:{ih:.1}px;\
                                            opacity:{opac:.2};transform-origin:{piv_x_pct:.1}% {piv_y_pct:.1}%;\
                                            transform:rotate({rot:.1}deg);",
                                    onmousedown: move |evt| {
                                        evt.stop_propagation();
                                        evt.prevent_default();
                                        live_sel.set(Some(sel_id_click.clone()));
                                        if let Some(cb) = &on_select {
                                            cb.call(Some(sel_id_click.clone()));
                                        }
                                        if !is_locked {
                                            let c = evt.data().client_coordinates();
                                            drag.set(StageDrag::Transform {
                                                item_idx: idx,
                                                handle: CanvasHandle::Move,
                                                start_cx: c.x,
                                                start_cy: c.y,
                                                orig_rect: (ix, iy, iw, ih),
                                            });
                                            spawn(async move {
                                                if let Some(el) = stage_el() {
                                                    if let Ok(r) = el.get_client_rect().await {
                                                        stage_origin.set(Some((r.origin.x, r.origin.y)));
                                                    }
                                                }
                                            });
                                        }
                                    },

                                    div {
                                        class: "cw-canvas-item-body",
                                        style: "background:rgba({rgb},0.24);border:1.5px solid rgba({rgb},0.68);",
                                        if let Some(src) = img_src {
                                            img { src: "{src}", alt: "{lbl}", class: "cw-canvas-item-img" }
                                        } else {
                                            span {
                                                class: "cw-text-xs cw-text-fg cw-truncate",
                                                style: "font-weight:700;",
                                                "{lbl}"
                                            }
                                            span {
                                                class: "cw-mono cw-text-muted",
                                                style: "font-size:10px;",
                                                "{iw:.0}×{ih:.0}"
                                            }
                                        }
                                    }

                                    if is_selected && !is_locked {
                                        div {
                                            class: "cw-gizmo-frame",
                                            if allow_rotate {
                                                span { class: "cw-gizmo-rot-stem" }
                                                span {
                                                    aria_label: "Rotate item",
                                                    title: "Drag to rotate (hold Shift to snap 15°)",
                                                    class: "cw-gizmo-rot-knob",
                                                    onmousedown: move |evt| {
                                                        evt.stop_propagation();
                                                        evt.prevent_default();
                                                        let c = evt.data().client_coordinates();
                                                        drag.set(StageDrag::Transform {
                                                            item_idx: idx,
                                                            handle: CanvasHandle::Rotate,
                                                            start_cx: c.x,
                                                            start_cy: c.y,
                                                            orig_rect: (ix, iy, iw, ih),
                                                        });
                                                        spawn(async move {
                                                            if let Some(el) = stage_el() {
                                                                if let Ok(r) = el.get_client_rect().await {
                                                                    stage_origin.set(Some((r.origin.x, r.origin.y)));
                                                                }
                                                            }
                                                        });
                                                    },
                                                }
                                            }

                                            for (h_kind, h_lbl, hx, hy) in RESIZE_HANDLES {
                                                span {
                                                    key: "{h_lbl}",
                                                    aria_label: "{h_lbl}",
                                                    class: "cw-gizmo-handle",
                                                    style: "left:{hx:.0}%;top:{hy:.0}%;cursor:{h_kind.cursor()};",
                                                    onmousedown: move |evt| {
                                                        evt.stop_propagation();
                                                        evt.prevent_default();
                                                        let c = evt.data().client_coordinates();
                                                        drag.set(StageDrag::Transform {
                                                            item_idx: idx,
                                                            handle: h_kind,
                                                            start_cx: c.x,
                                                            start_cy: c.y,
                                                            orig_rect: (ix, iy, iw, ih),
                                                        });
                                                    },
                                                }
                                            }

                                            if allow_pivot {
                                                span {
                                                    aria_label: "Pivot anchor point",
                                                    title: "Drag to relocate transform pivot",
                                                    class: "cw-gizmo-pivot",
                                                    style: "left:{piv_x_pct:.1}%;top:{piv_y_pct:.1}%;",
                                                    onmousedown: move |evt| {
                                                        evt.stop_propagation();
                                                        evt.prevent_default();
                                                        let c = evt.data().client_coordinates();
                                                        drag.set(StageDrag::Transform {
                                                            item_idx: idx,
                                                            handle: CanvasHandle::Pivot,
                                                            start_cx: c.x,
                                                            start_cy: c.y,
                                                            orig_rect: (ix, iy, iw, ih),
                                                        });
                                                        spawn(async move {
                                                            if let Some(el) = stage_el() {
                                                                if let Ok(r) = el.get_client_rect().await {
                                                                    stage_origin.set(Some((r.origin.x, r.origin.y)));
                                                                }
                                                            }
                                                        });
                                                    },
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            if show_hud {
                div {
                    class: "cw-canvas-hud",
                    onmousedown: move |evt| evt.stop_propagation(),
                    IconButton {
                        size: ControlSize::Sm,
                        variant: ButtonVariant::Subtle,
                        label: "Zoom out".to_string(),
                        icon: IconName::Minus,
                        onclick: move |_| {
                            let next = (live_zoom() - 0.15).clamp(0.4, 3.0);
                            live_zoom.set(next);
                            if let Some(cb) = &on_zoom_change {
                                cb.call(next);
                            }
                        },
                    }
                    span {
                        class: "cw-mono cw-text-xs cw-text-fg",
                        style: "min-width:44px;text-align:center;font-weight:700;",
                        "{(z * 100.0).round() as i32}%"
                    }
                    IconButton {
                        size: ControlSize::Sm,
                        variant: ButtonVariant::Subtle,
                        label: "Zoom in".to_string(),
                        icon: IconName::Plus,
                        onclick: move |_| {
                            let next = (live_zoom() + 0.15).clamp(0.4, 3.0);
                            live_zoom.set(next);
                            if let Some(cb) = &on_zoom_change {
                                cb.call(next);
                            }
                        },
                    }
                    IconButton {
                        size: ControlSize::Sm,
                        variant: ButtonVariant::Subtle,
                        label: "Reset view".to_string(),
                        icon: IconName::RotateCcw,
                        onclick: move |_| {
                            pan.set((0.0, 0.0));
                            live_zoom.set(1.0);
                            if let Some(cb) = &on_zoom_change {
                                cb.call(1.0);
                            }
                        },
                    }
                }
            }
        }
    }
}
