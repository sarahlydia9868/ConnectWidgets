use std::rc::Rc;

use dioxus::prelude::*;

use super::gizmo::{CanvasZoomHud, TransformGizmoOverlay};
use super::model::{
    snap_canvas_item_guides, AlignmentGuide, CanvasBackdrop, CanvasHandle, CanvasItem, GuideAxis,
};
use super::transform_math::{
    apply_canvas_resize_2d, apply_canvas_skew, compute_delta_rotation_deg,
    project_stage_delta_to_local, relocate_canvas_pivot, set_canvas_pivot_stationary,
};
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
        orig_rotation_deg: f64,
        orig_skew: (f64, f64),
        orig_pivot: (f64, f64),
    },
}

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
    #[props(default = true)] allow_skew: bool,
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
                    let mods = evt.modifiers();
                    let shift = mods.shift();
                    let alt = mods.alt();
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
                            orig_rotation_deg,
                            orig_skew,
                            orig_pivot,
                        } => {
                            let dx = (coords.x - start_cx) / cur_z;
                            let dy = (coords.y - start_cy) / cur_z;
                            let mut snapshot = live_items.read().clone();
                            let Some(cur_item) = snapshot.get(item_idx).cloned() else {
                                return;
                            };

                            if handle == CanvasHandle::Move {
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
                            } else if handle.is_rotate() {
                                let piv_x = orig_rect.0 + orig_rect.2 * orig_pivot.0;
                                let piv_y = orig_rect.1 + orig_rect.3 * orig_pivot.1;
                                if let Some((ox, oy)) = stage_origin() {
                                    let start_px = (start_cx - ox) / cur_z;
                                    let start_py = (start_cy - oy) / cur_z;
                                    let cur_px = (coords.x - ox) / cur_z;
                                    let cur_py = (coords.y - oy) / cur_z;
                                    snapshot[item_idx].rotation_deg = compute_delta_rotation_deg(
                                        orig_rotation_deg,
                                        piv_x,
                                        piv_y,
                                        start_px,
                                        start_py,
                                        cur_px,
                                        cur_py,
                                        shift,
                                    );
                                }
                            } else if handle.is_skew() {
                                let (local_dx, local_dy) =
                                    project_stage_delta_to_local(dx, dy, orig_rotation_deg);
                                let (nsx, nsy) = apply_canvas_skew(
                                    orig_skew,
                                    (orig_rect.2, orig_rect.3),
                                    orig_pivot,
                                    handle,
                                    local_dx,
                                    local_dy,
                                    shift,
                                );
                                snapshot[item_idx].skew_x_deg = nsx;
                                snapshot[item_idx].skew_y_deg = nsy;
                            } else if handle == CanvasHandle::Pivot {
                                let (nx, ny, npx, npy) = relocate_canvas_pivot(
                                    orig_rect,
                                    orig_rotation_deg,
                                    orig_skew,
                                    orig_pivot,
                                    dx,
                                    dy,
                                    shift,
                                );
                                snapshot[item_idx].x = nx;
                                snapshot[item_idx].y = ny;
                                snapshot[item_idx].pivot_x = npx;
                                snapshot[item_idx].pivot_y = npy;
                            } else {
                                let (nx, ny, nw, nh) = apply_canvas_resize_2d(
                                    orig_rect,
                                    orig_rotation_deg,
                                    orig_skew,
                                    orig_pivot,
                                    handle,
                                    dx,
                                    dy,
                                    lock_aspect_ratio || shift,
                                    alt,
                                    20.0,
                                );
                                snapshot[item_idx].x = nx;
                                snapshot[item_idx].y = ny;
                                snapshot[item_idx].width = nw;
                                snapshot[item_idx].height = nh;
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
            onmouseenter: move |_| {
                spawn(async move {
                    if let Some(el) = stage_el() {
                        if let Ok(r) = el.get_client_rect().await {
                            stage_origin.set(Some((r.origin.x, r.origin.y)));
                        }
                    }
                });
            },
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
                            let sx = item.skew_x_deg;
                            let sy = item.skew_y_deg;
                            let piv_x = item.pivot_x;
                            let piv_y = item.pivot_y;
                            let piv_x_pct = piv_x * 100.0;
                            let piv_y_pct = piv_y * 100.0;
                            let item_tf = item.css_transform();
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
                                                transform:{gh.css_transform()};",
                                    }
                                }

                                div {
                                    key: "{item_id}",
                                    "data-selected": "{is_selected}",
                                    "data-locked": "{is_locked}",
                                    class: "cw-canvas-item",
                                    style: "left:{ix:.1}px;top:{iy:.1}px;width:{iw:.1}px;height:{ih:.1}px;\
                                            opacity:{opac:.2};transform-origin:{piv_x_pct:.1}% {piv_y_pct:.1}%;\
                                            transform:{item_tf};",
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
                                                orig_rotation_deg: rot,
                                                orig_skew: (sx, sy),
                                                orig_pivot: (piv_x, piv_y),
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
                                        TransformGizmoOverlay {
                                            allow_rotate,
                                            allow_skew,
                                            allow_pivot,
                                            pivot_x_pct: piv_x_pct,
                                            pivot_y_pct: piv_y_pct,
                                            skew_x_deg: sx,
                                            skew_y_deg: sy,
                                            on_begin_handle: EventHandler::new(move |(h_kind, cx, cy)| {
                                                drag.set(StageDrag::Transform {
                                                    item_idx: idx,
                                                    handle: h_kind,
                                                    start_cx: cx,
                                                    start_cy: cy,
                                                    orig_rect: (ix, iy, iw, ih),
                                                    orig_rotation_deg: rot,
                                                    orig_skew: (sx, sy),
                                                    orig_pivot: (piv_x, piv_y),
                                                });
                                                spawn(async move {
                                                    if let Some(el) = stage_el() {
                                                        if let Ok(r) = el.get_client_rect().await {
                                                            stage_origin.set(Some((r.origin.x, r.origin.y)));
                                                        }
                                                    }
                                                });
                                            }),
                                            on_reset_pivot: EventHandler::new(move |_| {
                                                let mut snapshot = live_items.read().clone();
                                                if let Some(cur) = snapshot.get_mut(idx) {
                                                    let (nx, ny, npx, npy) = set_canvas_pivot_stationary(
                                                        (cur.x, cur.y),
                                                        (cur.width, cur.height),
                                                        cur.rotation_deg,
                                                        (cur.skew_x_deg, cur.skew_y_deg),
                                                        (cur.pivot_x, cur.pivot_y),
                                                        (0.5, 0.5),
                                                    );
                                                    cur.x = nx;
                                                    cur.y = ny;
                                                    cur.pivot_x = npx;
                                                    cur.pivot_y = npy;
                                                    live_items.set(snapshot.clone());
                                                    if let Some(cb) = &on_change_items {
                                                        cb.call(snapshot);
                                                    }
                                                }
                                            }),
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            if show_hud {
                CanvasZoomHud {
                    zoom: z,
                    on_zoom_step: EventHandler::new(move |delta: f64| {
                        let next = (live_zoom() + delta).clamp(0.4, 3.0);
                        live_zoom.set(next);
                        if let Some(cb) = &on_zoom_change {
                            cb.call(next);
                        }
                    }),
                    on_reset_view: EventHandler::new(move |_| {
                        pan.set((0.0, 0.0));
                        live_zoom.set(1.0);
                        if let Some(cb) = &on_zoom_change {
                            cb.call(1.0);
                        }
                    }),
                }
            }
        }
    }
}
