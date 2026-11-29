use std::rc::Rc;

use dioxus::prelude::*;

use super::window_shelf::{
    compute_resized_rect_bounded, compute_snapped_rect, detect_window_snap_zone, ResizeDirection,
    WindowRect, WindowSnapPreview, WindowSnapZone,
};
use crate::icons::{Icon, IconName};
use crate::theme::use_connect_theme;

fn mouse_xy(evt: &MouseEvent) -> (f64, f64) {
    let c = evt.data().client_coordinates();
    (c.x, c.y)
}

fn touch_xy(evt: &TouchEvent) -> Option<(f64, f64)> {
    evt.data().touches().first().map(|t| {
        let c = t.client_coordinates();
        (c.x, c.y)
    })
}

#[allow(clippy::too_many_arguments)]
fn apply_drag_step(
    state: DragAction,
    cx: f64,
    cy: f64,
    mut rect: Signal<WindowRect>,
    vp: (f64, f64),
    inline_mode: bool,
    min_bound: f64,
    min_width: f64,
    min_height: f64,
    max_width: f64,
    max_height: f64,
) {
    let (vw, vh) = vp;
    let eff_min_w = if inline_mode {
        min_width.min(180.0)
    } else if vw > 80.0 {
        min_width.min((vw - 56.0).max(190.0))
    } else {
        min_width
    };
    let eff_min_h = min_height.min(160.0);
    let eff_max_w = if !inline_mode && vw > 80.0 {
        max_width.min((vw - 16.0).max(eff_min_w))
    } else {
        max_width
    };
    let eff_max_h = if !inline_mode && vh > 100.0 {
        max_height.min((vh - 24.0).max(eff_min_h))
    } else {
        max_height
    };

    match state {
        DragAction::Move { start_x, start_y, orig_x, orig_y } => {
            let mut cur = rect();
            let min_x = (72.0 - cur.width).min(min_bound);
            let max_x = if vw > 80.0 { (vw - 72.0).max(min_bound) } else { 4000.0 };
            let max_y = if vh > 80.0 { (vh - 64.0).max(min_bound) } else { 4000.0 };
            cur.x = (orig_x + cx - start_x).clamp(min_x, max_x);
            cur.y = (orig_y + cy - start_y).clamp(min_bound, max_y);
            rect.set(cur);
        }
        DragAction::Resize { dir, start_x, start_y, origin } => {
            rect.set(compute_resized_rect_bounded(
                origin,
                dir,
                cx - start_x,
                cy - start_y,
                eff_min_w,
                eff_min_h,
                eff_max_w,
                eff_max_h,
                min_bound,
                min_bound,
            ));
        }
        DragAction::Idle => {}
    }
}

#[derive(Clone, Copy, PartialEq)]
enum DragAction {
    Idle,
    Move { start_x: f64, start_y: f64, orig_x: f64, orig_y: f64 },
    Resize { dir: ResizeDirection, start_x: f64, start_y: f64, origin: WindowRect },
}

#[component]
pub fn ResizableWindow(
    is_open: bool,
    on_close: EventHandler<MouseEvent>,
    title: String,
    #[props(default)] subtitle: Option<String>,
    #[props(default)] icon: Option<IconName>,
    #[props(default)] default_rect: WindowRect,
    #[props(default = 300.0)] min_width: f64,
    #[props(default = 200.0)] min_height: f64,
    #[props(default = 1600.0)] max_width: f64,
    #[props(default = 1100.0)] max_height: f64,
    #[props(default = true)] maximizable: bool,
    #[props(default = true)] minimizable: bool,
    #[props(default = true)] allow_ghost: bool,
    #[props(default = false)] show_size_badge: bool,
    #[props(default = false)] inline_mode: bool,
    #[props(default = 54)] z_index: u32,
    #[props(default)] on_focus: Option<EventHandler<()>>,
    #[props(default)] on_minimize_to_shelf: Option<EventHandler<()>>,
    #[props(default)] footer: Option<Element>,
    children: Element,
) -> Element {
    let theme = use_connect_theme();
    let mut rect = use_signal(|| default_rect);
    let mut pre_max = use_signal(|| default_rect);
    let mut maximized = use_signal(|| false);
    let mut minimized = use_signal(|| false);
    let mut ghost_mode = use_signal(|| false);
    let mut snap_preview: Signal<Option<WindowSnapZone>> = use_signal(|| None);
    let mut vp_dims = use_signal(|| (1280.0_f64, 840.0_f64));
    let mut window_el: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let mut drag = use_signal(|| DragAction::Idle);

    if !is_open {
        return rsx! {};
    }

    let r = rect();
    let is_max = maximized();
    let is_min = minimized();
    let is_ghost = ghost_mode();
    let active_drag = drag();
    let is_dragging = !matches!(active_drag, DragAction::Idle);
    let shield_cursor = match active_drag {
        DragAction::Idle => "",
        DragAction::Move { .. } => "var(--cw-cursor-grabbing)",
        DragAction::Resize { dir, .. } => dir.cursor(),
    };

    let min_bound = if inline_mode { 0.0 } else { 8.0 };
    let frame_style = if inline_mode {
        if is_min {
            format!(
                "position:relative;width:{}px;max-width:100%;border-radius:22px;display:flex;flex-direction:column;",
                r.width.round()
            )
        } else {
            format!(
                "position:relative;width:{}px;height:{}px;max-width:100%;border-radius:22px;display:flex;flex-direction:column;",
                r.width.round(),
                r.height.round()
            )
        }
    } else if is_max {
        format!(
            "position:fixed;top:calc(12px + var(--cw-safe-top, 0px));right:12px;\
             bottom:calc(12px + var(--cw-safe-bottom, 0px));left:12px;\
             z-index:{z_index};border-radius:18px;display:flex;flex-direction:column;"
        )
    } else if is_min {
        let rx = r.x.round();
        let ry = r.y.round();
        let rw = r.width.round();
        format!(
            "position:fixed;left:{rx}px;top:max({ry}px,calc(8px + var(--cw-safe-top, 0px)));\
             width:{rw}px;max-width:calc(100vw - 16px);\
             z-index:{z_index};border-radius:22px;display:flex;flex-direction:column;"
        )
    } else {
        let rx = r.x.round();
        let ry = r.y.round();
        let rw = r.width.round();
        let rh = r.height.round();
        format!(
            "position:fixed;left:{rx}px;top:max({ry}px,calc(8px + var(--cw-safe-top, 0px)));\
             width:{rw}px;height:{rh}px;max-width:calc(100vw - 16px);\
             max-height:calc(100dvh - var(--cw-safe-top, 0px) - var(--cw-safe-bottom, 0px) - 16px);\
             z-index:{z_index};border-radius:22px;display:flex;flex-direction:column;"
        )
    };

    let size_text = format!("{} × {}", r.width.round() as i32, r.height.round() as i32);
    let header_border = if is_min { "" } else { "border-bottom:1px solid var(--cw-border);" };
    let header_cursor = if is_max || inline_mode {
        "cursor:default;"
    } else if matches!(active_drag, DragAction::Move { .. }) {
        "cursor:var(--cw-cursor-grabbing);"
    } else {
        "cursor:var(--cw-cursor-grab);"
    };
    let min_label = if is_min { "Expand window" } else { "Minimize window" };
    let max_label = if is_max { "Restore window" } else { "Maximize window" };
    let ghost_label = if is_ghost { "Disable peek mode" } else { "Enable peek mode" };
    let resize_dirs: &[ResizeDirection] = if inline_mode {
        &ResizeDirection::INLINE
    } else {
        &ResizeDirection::ALL
    };

    rsx! {
        if let Some(zone) = snap_preview() {
            WindowSnapPreview { zone }
        }

        if is_dragging {
            div {
                style: "position:fixed;inset:0;z-index:9999;cursor:{shield_cursor};user-select:none;touch-action:none;",
                onmousemove: move |evt| {
                    if evt.data().held_buttons().is_empty() {
                        drag.set(DragAction::Idle);
                        snap_preview.set(None);
                        return;
                    }
                    let (cx, cy) = mouse_xy(&evt);
                    let cur_action = drag();
                    apply_drag_step(cur_action, cx, cy, rect, vp_dims(), inline_mode, min_bound, min_width, min_height, max_width, max_height);
                    if !inline_mode && matches!(cur_action, DragAction::Move { .. }) {
                        snap_preview.set(detect_window_snap_zone(cx, cy, vp_dims().0));
                    }
                },
                onmouseup: move |_| {
                    if let Some(zone) = snap_preview() {
                        let (vw, vh) = vp_dims();
                        if zone == WindowSnapZone::Maximize {
                            pre_max.set(rect());
                            maximized.set(true);
                        } else {
                            maximized.set(false);
                            rect.set(compute_snapped_rect(zone, vw, vh));
                        }
                    }
                    snap_preview.set(None);
                    drag.set(DragAction::Idle);
                },
            }
        }

        div {
            role: "dialog",
            aria_label: "{title}",
            "data-ghost": "{is_ghost}",
            "data-dragging": "{is_dragging}",
            class: "cw-window cw-anim-pop",
            style: "{frame_style}",
            onmounted: move |evt| {
                let rc = evt.data();
                window_el.set(Some(rc.clone()));
                spawn(async move {
                    let (vw, vh) = theme.viewport_size().await;
                    vp_dims.set((vw, vh));
                    if inline_mode {
                        if let Ok(dr) = rc.get_client_rect().await {
                            if dr.size.width > 40.0 && dr.size.width + 2.0 < rect().width {
                                rect.write().width = dr.size.width;
                            }
                        }
                    } else if vw > 80.0 {
                        let cur = rect();
                        let pad_w = if vw < 560.0 { 40.0 } else { 24.0 };
                        let fw = cur.width.min((vw - pad_w).max(200.0));
                        let fh = cur.height.min((vh - 96.0).max(180.0));
                        let fx = cur.x.clamp(12.0, (vw - fw - 12.0).max(12.0));
                        let fy = cur.y.clamp(48.0, (vh - fh - 24.0).max(48.0));
                        if (fw - cur.width).abs() > 0.5
                            || (fh - cur.height).abs() > 0.5
                            || (fx - cur.x).abs() > 0.5
                            || (fy - cur.y).abs() > 0.5
                        {
                            rect.set(WindowRect { x: fx, y: fy, width: fw, height: fh });
                        }
                    }
                });
            },
            onmousedown: move |_| {
                if let Some(f) = &on_focus {
                    f.call(());
                }
            },
            ontouchmove: move |evt| {
                if !matches!(drag(), DragAction::Idle) {
                    if let Some((cx, cy)) = touch_xy(&evt) {
                        evt.prevent_default();
                        apply_drag_step(drag(), cx, cy, rect, vp_dims(), inline_mode, min_bound, min_width, min_height, max_width, max_height);
                    }
                }
            },
            ontouchend: move |_| {
                snap_preview.set(None);
                drag.set(DragAction::Idle);
            },
            ontouchcancel: move |_| {
                snap_preview.set(None);
                drag.set(DragAction::Idle);
            },
            div {
                class: "cw-window-header",
                style: "{header_border}{header_cursor}",
                onmousedown: move |evt| {
                    if let Some(f) = &on_focus {
                        f.call(());
                    }
                    if !maximized() && !inline_mode {
                        evt.prevent_default();
                        let (cx, cy) = mouse_xy(&evt);
                        let cur = rect();
                        drag.set(DragAction::Move {
                            start_x: cx,
                            start_y: cy,
                            orig_x: cur.x,
                            orig_y: cur.y,
                        });
                        spawn(async move {
                            vp_dims.set(theme.viewport_size().await);
                        });
                    }
                },
                ontouchstart: move |evt| {
                    if let Some(f) = &on_focus {
                        f.call(());
                    }
                    if !maximized() && !inline_mode {
                        if let Some((cx, cy)) = touch_xy(&evt) {
                            evt.prevent_default();
                            let cur = rect();
                            drag.set(DragAction::Move {
                                start_x: cx,
                                start_y: cy,
                                orig_x: cur.x,
                                orig_y: cur.y,
                            });
                            spawn(async move {
                                vp_dims.set(theme.viewport_size().await);
                            });
                        }
                    }
                },
                ondoubleclick: move |_| {
                    if maximizable && !inline_mode {
                        if !maximized() {
                            pre_max.set(rect());
                            minimized.set(false);
                            maximized.set(true);
                        } else {
                            maximized.set(false);
                            rect.set(pre_max());
                        }
                    }
                },
                div {
                    style: "display:flex;align-items:center;gap:10px;flex:1 1 0%;min-width:0;",
                    if let Some(ic) = icon {
                        span {
                            style: "width:28px;height:28px;border-radius:9px;background:rgba(var(--cw-accent-rgb),0.15);\
                                    border:1px solid rgba(var(--cw-accent-border-rgb),0.32);display:flex;align-items:center;justify-content:center;flex-shrink:0;",
                            Icon { name: ic, size: 15, class: "cw-text-accent".to_string() }
                        }
                    }
                    div {
                        style: "display:flex;flex-direction:column;gap:1px;min-width:0;flex:1 1 0%;",
                        h3 {
                            class: "cw-text-sm cw-text-fg cw-truncate",
                            style: "font-weight:700;line-height:1.3;",
                            "{title}"
                        }
                        if !is_min {
                            if let Some(sub) = &subtitle {
                                p {
                                    class: "cw-text-xs cw-text-muted cw-truncate",
                                    style: "line-height:1.3;",
                                    "{sub}"
                                }
                            }
                        }
                    }
                }

                div {
                    style: "display:flex;align-items:center;gap:4px;flex-shrink:0;",
                    onmousedown: move |evt| evt.stop_propagation(),
                    ontouchstart: move |evt| evt.stop_propagation(),
                    if show_size_badge && !is_min {
                        span {
                            class: "cw-mono cw-text-muted",
                            style: "padding:2px 8px;margin-right:4px;border-radius:8px;font-size:10.5px;\
                                    background:var(--cw-bg-subtle);border:1px solid var(--cw-border);",
                            "{size_text}"
                        }
                    }
                    if allow_ghost {
                        button {
                            r#type: "button",
                            aria_label: "{ghost_label}",
                            title: "{ghost_label}",
                            class: if is_ghost { "cw-btn-accent" } else { "cw-btn-subtle" },
                            style: "width:28px;height:28px;border-radius:999px;display:flex;align-items:center;justify-content:center;cursor:pointer;",
                            onclick: move |_| ghost_mode.set(!is_ghost),
                            Icon { name: if is_ghost { IconName::EyeOff } else { IconName::Eye }, size: 13 }
                        }
                    }
                    if minimizable {
                        button {
                            r#type: "button",
                            aria_label: "{min_label}",
                            title: "{min_label}",
                            class: "cw-btn-subtle",
                            style: "width:28px;height:28px;border-radius:999px;display:flex;align-items:center;justify-content:center;cursor:pointer;",
                            onclick: move |_| {
                                if let Some(shelf_cb) = &on_minimize_to_shelf {
                                    shelf_cb.call(());
                                } else {
                                    minimized.set(!is_min);
                                }
                            },
                            Icon {
                                name: if is_min { IconName::Plus } else { IconName::Minus },
                                size: 14,
                            }
                        }
                    }
                    if maximizable && !inline_mode {
                        button {
                            r#type: "button",
                            aria_label: "{max_label}",
                            title: "{max_label}",
                            class: "cw-btn-subtle",
                            style: "width:28px;height:28px;border-radius:999px;display:flex;align-items:center;justify-content:center;cursor:pointer;",
                            onclick: move |_| {
                                if !maximized() {
                                    pre_max.set(rect());
                                    minimized.set(false);
                                    maximized.set(true);
                                } else {
                                    maximized.set(false);
                                    rect.set(pre_max());
                                }
                            },
                            Icon {
                                name: if is_max { IconName::Minimize } else { IconName::Maximize },
                                size: 13,
                            }
                        }
                    }
                    button {
                        r#type: "button",
                        aria_label: "Close window",
                        title: "Close window",
                        class: "cw-btn-subtle",
                        style: "width:28px;height:28px;border-radius:999px;display:flex;align-items:center;justify-content:center;cursor:pointer;",
                        onclick: move |evt| on_close.call(evt),
                        Icon { name: IconName::X, size: 14 }
                    }
                }
            }

            if !is_min {
                div {
                    style: "flex:1 1 0%;min-height:0;overflow-y:auto;padding:16px 18px;display:flex;flex-direction:column;",
                    {children}
                }
                if let Some(ft) = footer {
                    div {
                        style: "padding:11px 18px;border-top:1px solid var(--cw-border);background:var(--cw-bg-subtle);\
                                border-bottom-left-radius:22px;border-bottom-right-radius:22px;flex-shrink:0;",
                        {ft}
                    }
                }

                if !is_max {
                    for dir in resize_dirs.iter().copied() {
                        {
                            let d = dir;
                            rsx! {
                                div {
                                    key: "{d.aria_label()}",
                                    role: "separator",
                                    aria_label: "{d.aria_label()}",
                                    class: "{d.handle_class()}",
                                    onmousedown: move |evt| {
                                        evt.stop_propagation();
                                        evt.prevent_default();
                                        if let Some(f) = &on_focus {
                                            f.call(());
                                        }
                                        let (cx, cy) = mouse_xy(&evt);
                                        drag.set(DragAction::Resize {
                                            dir: d,
                                            start_x: cx,
                                            start_y: cy,
                                            origin: rect(),
                                        });
                                    },
                                    ontouchstart: move |evt| {
                                        evt.stop_propagation();
                                        evt.prevent_default();
                                        if let Some(f) = &on_focus {
                                            f.call(());
                                        }
                                        if let Some((cx, cy)) = touch_xy(&evt) {
                                            let cur = rect();
                                            drag.set(DragAction::Resize {
                                                dir: d,
                                                start_x: cx,
                                                start_y: cy,
                                                origin: cur,
                                            });
                                            if let Some(el) = window_el() {
                                                spawn(async move {
                                                    if let Ok(dr) = el.get_client_rect().await {
                                                        if dr.size.width > 40.0 && dr.size.height > 40.0 {
                                                            let synced = WindowRect {
                                                                x: if inline_mode { 0.0 } else { dr.origin.x },
                                                                y: if inline_mode { 0.0 } else { dr.origin.y },
                                                                width: dr.size.width,
                                                                height: dr.size.height,
                                                            };
                                                            if matches!(drag(), DragAction::Resize { .. }) {
                                                                drag.set(DragAction::Resize {
                                                                    dir: d,
                                                                    start_x: cx,
                                                                    start_y: cy,
                                                                    origin: synced,
                                                                });
                                                            }
                                                        }
                                                    }
                                                });
                                            }
                                        }
                                    },
                                    if matches!(d, ResizeDirection::Se) {
                                        svg {
                                            view_box: "0 0 12 12",
                                            width: "12",
                                            height: "12",
                                            style: "position:absolute;right:8px;bottom:8px;opacity:0.65;pointer-events:none;",
                                            path {
                                                d: "M10 3L3 10M10 7L7 10",
                                                stroke: "currentColor",
                                                stroke_width: "1.5",
                                                stroke_linecap: "round",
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
    }
}
