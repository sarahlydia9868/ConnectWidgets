use dioxus::prelude::*;

use super::gizmo::TransformGizmoOverlay;
use super::model::{CanvasHandle, CanvasItem};
use crate::icons::{Icon, IconName};
use crate::studio::timeline::track_color_rgb;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CanvasQuickAction {
    Duplicate,
    FlipHorizontal,
    FlipVertical,
    ResetTransform,
    ToggleLock,
    BringToFront,
    Delete,
}

/// Applies a quick contextual action to `target_id` inside `items` and returns the
/// updated primary selected item ID (`None` when the item was deleted).
pub fn apply_canvas_quick_action(
    items: &mut Vec<CanvasItem>,
    target_id: &str,
    action: CanvasQuickAction,
) -> Option<String> {
    let idx = items.iter().position(|it| it.id == target_id)?;
    match action {
        CanvasQuickAction::Duplicate => {
            let mut copy = items[idx].clone();
            let base = copy.id.clone();
            let mut suffix = 2_u32;
            loop {
                let candidate = format!("{base}-copy-{suffix}");
                if !items.iter().any(|x| x.id == candidate) {
                    copy.id = candidate;
                    break;
                }
                suffix += 1;
            }
            copy.label = format!("{} Copy", copy.label);
            copy.x += 18.0;
            copy.y += 18.0;
            copy.locked = false;
            let new_id = copy.id.clone();
            items.push(copy);
            Some(new_id)
        }
        CanvasQuickAction::FlipHorizontal => {
            items[idx].flip_x = !items[idx].flip_x;
            Some(target_id.to_string())
        }
        CanvasQuickAction::FlipVertical => {
            items[idx].flip_y = !items[idx].flip_y;
            Some(target_id.to_string())
        }
        CanvasQuickAction::ResetTransform => {
            items[idx].rotation_deg = 0.0;
            items[idx].skew_x_deg = 0.0;
            items[idx].skew_y_deg = 0.0;
            items[idx].flip_x = false;
            items[idx].flip_y = false;
            Some(target_id.to_string())
        }
        CanvasQuickAction::ToggleLock => {
            items[idx].locked = !items[idx].locked;
            Some(target_id.to_string())
        }
        CanvasQuickAction::BringToFront => {
            if idx + 1 < items.len() {
                let item = items.remove(idx);
                items.push(item);
            }
            Some(target_id.to_string())
        }
        CanvasQuickAction::Delete => {
            items.remove(idx);
            None
        }
    }
}

/// Computes stage-clamped `(center_x, top_y)` coordinates for the floating contextual bar.
pub fn compute_context_bar_anchor(item: &CanvasItem, stage_size: (f64, f64)) -> (f64, f64) {
    let (sw, sh) = stage_size;
    let cx = (item.x + item.width * 0.5).clamp(112.0, (sw - 112.0).max(112.0));
    let ty = if item.y >= 46.0 {
        item.y - 40.0
    } else {
        (item.y + item.height + 10.0).min((sh - 38.0).max(8.0))
    };
    (cx, ty)
}

#[component]
pub fn ContextualFloatingBar(
    item: CanvasItem,
    stage_width: f64,
    stage_height: f64,
    zoom: f64,
    on_action: EventHandler<CanvasQuickAction>,
) -> Element {
    let (cx, ty) = compute_context_bar_anchor(&item, (stage_width, stage_height));
    let inv_zoom = (1.0 / zoom.max(0.25)).clamp(0.45, 2.5);
    let is_locked = item.locked;
    let lock_title = if is_locked { "Unlock layer" } else { "Lock layer" };

    rsx! {
        div {
            role: "toolbar",
            aria_label: "Selected layer quick actions",
            class: "cw-canvas-ctx-bar cw-flyout cw-anim-pop",
            style: "left:{cx:.1}px;top:{ty:.1}px;transform:translateX(-50%) scale({inv_zoom:.3});",
            onmousedown: move |evt| evt.stop_propagation(),
            ontouchstart: move |evt| evt.stop_propagation(),
            button {
                r#type: "button",
                title: "Duplicate layer",
                aria_label: "Duplicate layer",
                class: "cw-ctx-bar-btn",
                onclick: move |_| on_action.call(CanvasQuickAction::Duplicate),
                Icon { name: IconName::Copy, size: 13 }
            }
            button {
                r#type: "button",
                title: "Flip horizontal",
                aria_label: "Flip horizontal",
                "data-active": "{item.flip_x}",
                class: "cw-ctx-bar-btn",
                onclick: move |_| on_action.call(CanvasQuickAction::FlipHorizontal),
                span { class: "cw-mono", style: "font-size:10px;font-weight:800;", "⇄" }
            }
            button {
                r#type: "button",
                title: "Flip vertical",
                aria_label: "Flip vertical",
                "data-active": "{item.flip_y}",
                class: "cw-ctx-bar-btn",
                onclick: move |_| on_action.call(CanvasQuickAction::FlipVertical),
                span { class: "cw-mono", style: "font-size:10px;font-weight:800;", "⇅" }
            }
            button {
                r#type: "button",
                title: "Reset rotation, skew & flip",
                aria_label: "Reset transform",
                class: "cw-ctx-bar-btn",
                onclick: move |_| on_action.call(CanvasQuickAction::ResetTransform),
                Icon { name: IconName::RotateCcw, size: 13 }
            }
            button {
                r#type: "button",
                title: "Bring to front",
                aria_label: "Bring to front",
                class: "cw-ctx-bar-btn",
                onclick: move |_| on_action.call(CanvasQuickAction::BringToFront),
                Icon { name: IconName::Layers, size: 13 }
            }
            button {
                r#type: "button",
                title: "{lock_title}",
                aria_label: "{lock_title}",
                "data-active": "{is_locked}",
                class: "cw-ctx-bar-btn",
                onclick: move |_| on_action.call(CanvasQuickAction::ToggleLock),
                Icon { name: if is_locked { IconName::Lock } else { IconName::Unlock }, size: 13 }
            }
            span { class: "cw-ctx-bar-sep" }
            button {
                r#type: "button",
                title: "Delete layer",
                aria_label: "Delete layer",
                class: "cw-ctx-bar-btn cw-ctx-bar-danger",
                onclick: move |_| on_action.call(CanvasQuickAction::Delete),
                Icon { name: IconName::Trash, size: 13 }
            }
        }
    }
}

#[component]
pub(crate) fn CanvasStageItemView(
    idx: usize,
    item: CanvasItem,
    zoom: f64,
    is_selected: bool,
    show_ghosts: bool,
    allow_rotate: bool,
    allow_skew: bool,
    allow_pivot: bool,
    on_item_down: EventHandler<(usize, String, f64, f64, bool)>,
    on_begin_handle: EventHandler<(usize, CanvasHandle, f64, f64)>,
    on_reset_pivot: EventHandler<usize>,
) -> Element {
    let item_id = item.id.clone();
    let click_id = item.id.clone();
    let touch_id = item.id.clone();
    let is_locked = item.locked;
    let rgb = track_color_rgb(&item.color_hex);
    let piv_x_pct = item.pivot_x * 100.0;
    let piv_y_pct = item.pivot_y * 100.0;
    let item_tf = item.css_transform();
    let ghosts = if show_ghosts {
        item.ghosts.clone()
    } else {
        Vec::new()
    };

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
            "data-selected": "{is_selected}",
            "data-locked": "{is_locked}",
            class: "cw-canvas-item",
            style: "left:{item.x:.1}px;top:{item.y:.1}px;width:{item.width:.1}px;height:{item.height:.1}px;\
                    opacity:{item.opacity:.2};transform-origin:{piv_x_pct:.1}% {piv_y_pct:.1}%;\
                    transform:{item_tf};",
            onmousedown: move |evt| {
                evt.stop_propagation();
                evt.prevent_default();
                let c = evt.data().client_coordinates();
                on_item_down.call((idx, click_id.clone(), c.x, c.y, evt.modifiers().shift()));
            },
            ontouchstart: move |evt| {
                if let Some(t) = evt.data().touches().first() {
                    evt.stop_propagation();
                    evt.prevent_default();
                    let c = t.client_coordinates();
                    on_item_down.call((idx, touch_id.clone(), c.x, c.y, false));
                }
            },

            div {
                class: "cw-canvas-item-body",
                style: "background:rgba({rgb},0.24);border:1.5px solid rgba({rgb},0.68);",
                if let Some(src) = &item.image_src {
                    img { src: "{src}", alt: "{item.label}", class: "cw-canvas-item-img" }
                } else {
                    span {
                        class: "cw-text-xs cw-text-fg cw-truncate",
                        style: "font-weight:700;",
                        "{item.label}"
                    }
                    span {
                        class: "cw-mono cw-text-muted",
                        style: "font-size:10px;",
                        "{item.width:.0}×{item.height:.0}"
                    }
                }
            }

            if is_selected && !is_locked {
                TransformGizmoOverlay {
                    allow_rotate,
                    allow_skew,
                    allow_pivot,
                    zoom,
                    pivot_x_pct: piv_x_pct,
                    pivot_y_pct: piv_y_pct,
                    skew_x_deg: item.skew_x_deg,
                    skew_y_deg: item.skew_y_deg,
                    on_begin_handle: EventHandler::new(move |(h_kind, cx, cy)| {
                        on_begin_handle.call((idx, h_kind, cx, cy));
                    }),
                    on_reset_pivot: EventHandler::new(move |_| on_reset_pivot.call(idx)),
                }
            }
        }
    }
}
