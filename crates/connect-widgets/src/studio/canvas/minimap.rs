use std::rc::Rc;

use dioxus::prelude::*;

use super::model::CanvasItem;
use crate::studio::timeline::track_color_rgb;

/// Computes the viewport lens `(left, top, width, height)` inside a minimap of size `(map_w, map_h)`.
pub fn compute_minimap_lens(
    stage_w: f64,
    stage_h: f64,
    pan_x: f64,
    pan_y: f64,
    zoom: f64,
    map_w: f64,
    map_h: f64,
) -> (f64, f64, f64, f64) {
    let sw = stage_w.max(1.0);
    let sh = stage_h.max(1.0);
    let z = zoom.max(0.2);
    let lw = (map_w / z).clamp(16.0, map_w);
    let lh = (map_h / z).clamp(12.0, map_h);
    let cx = map_w * 0.5 - (pan_x / sw) * (map_w / z);
    let cy = map_h * 0.5 - (pan_y / sh) * (map_h / z);
    let lx = (cx - lw * 0.5).clamp(0.0, (map_w - lw).max(0.0));
    let ly = (cy - lh * 0.5).clamp(0.0, (map_h - lh).max(0.0));
    (lx, ly, lw, lh)
}

#[component]
pub fn CanvasMinimap(
    stage_width: f64,
    stage_height: f64,
    items: Vec<CanvasItem>,
    #[props(default = (0.0, 0.0))] pan: (f64, f64),
    #[props(default = 1.0)] zoom: f64,
    #[props(default = 132.0)] map_width: f64,
    #[props(default)] on_pan_change: Option<EventHandler<(f64, f64)>>,
) -> Element {
    let sw = stage_width.max(60.0);
    let sh = stage_height.max(45.0);
    let mw = map_width.max(80.0);
    let mh = (mw * (sh / sw)).max(48.0);
    let scale = mw / sw;

    let mut map_el: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let mut drag_orig: Signal<Option<(f64, f64)>> = use_signal(|| None);

    let (lx, ly, lw, lh) = compute_minimap_lens(sw, sh, pan.0, pan.1, zoom, mw, mh);

    let emit_pan_from_client = move |cx: f64, cy: f64, ox: f64, oy: f64| {
        let rel_x = ((cx - ox) / mw).clamp(0.0, 1.0) - 0.5;
        let rel_y = ((cy - oy) / mh).clamp(0.0, 1.0) - 0.5;
        let next_pan_x = -rel_x * sw * zoom.max(0.2);
        let next_pan_y = -rel_y * sh * zoom.max(0.2);
        if let Some(cb) = &on_pan_change {
            cb.call((next_pan_x, next_pan_y));
        }
    };

    rsx! {
        if drag_orig().is_some() {
            div {
                style: "position:fixed;inset:0;z-index:9999;cursor:var(--cw-cursor-grabbing);user-select:none;touch-action:none;",
                onmousemove: move |evt| {
                    if evt.data().held_buttons().is_empty() {
                        drag_orig.set(None);
                        return;
                    }
                    if let Some((ox, oy)) = drag_orig() {
                        let c = evt.data().client_coordinates();
                        emit_pan_from_client(c.x, c.y, ox, oy);
                    }
                },
                onmouseup: move |_| drag_orig.set(None),
            }
        }

        div {
            aria_label: "Stage viewport minimap",
            title: "Drag minimap to navigate viewport",
            class: "cw-canvas-minimap",
            style: "width:{mw:.1}px;height:{mh:.1}px;touch-action:none;",
            onmounted: move |evt| map_el.set(Some(evt.data())),
            onmousedown: move |evt| {
                evt.stop_propagation();
                evt.prevent_default();
                let c = evt.data().client_coordinates();
                spawn(async move {
                    if let Some(el) = map_el() {
                        if let Ok(r) = el.get_client_rect().await {
                            drag_orig.set(Some((r.origin.x, r.origin.y)));
                            emit_pan_from_client(c.x, c.y, r.origin.x, r.origin.y);
                        }
                    }
                });
            },
            ontouchstart: move |evt| {
                if let Some(t) = evt.data().touches().first() {
                    evt.stop_propagation();
                    evt.prevent_default();
                    let c = t.client_coordinates();
                    spawn(async move {
                        if let Some(el) = map_el() {
                            if let Ok(r) = el.get_client_rect().await {
                                drag_orig.set(Some((r.origin.x, r.origin.y)));
                                emit_pan_from_client(c.x, c.y, r.origin.x, r.origin.y);
                            }
                        }
                    });
                }
            },
            ontouchmove: move |evt| {
                if let (Some((ox, oy)), Some(t)) = (drag_orig(), evt.data().touches().first()) {
                    evt.stop_propagation();
                    evt.prevent_default();
                    let c = t.client_coordinates();
                    emit_pan_from_client(c.x, c.y, ox, oy);
                }
            },
            ontouchend: move |_| drag_orig.set(None),
            ontouchcancel: move |_| drag_orig.set(None),

            for it in items.iter().filter(|i| i.visible) {
                {
                    let rgb = track_color_rgb(&it.color_hex);
                    let rx = (it.x * scale).clamp(0.0, mw - 2.0);
                    let ry = (it.y * scale).clamp(0.0, mh - 2.0);
                    let rw = (it.width * scale).max(3.0).min(mw - rx);
                    let rh = (it.height * scale).max(3.0).min(mh - ry);
                    rsx! {
                        span {
                            key: "mm-{it.id}",
                            style: "position:absolute;left:{rx:.1}px;top:{ry:.1}px;width:{rw:.1}px;height:{rh:.1}px;\
                                    border-radius:2px;background:rgba({rgb},0.65);border:1px solid rgba({rgb},0.95);pointer-events:none;",
                        }
                    }
                }
            }

            span {
                class: "cw-minimap-lens",
                style: "left:{lx:.1}px;top:{ly:.1}px;width:{lw:.1}px;height:{lh:.1}px;",
            }
        }
    }
}
