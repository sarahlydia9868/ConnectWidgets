use std::rc::Rc;

use dioxus::prelude::*;

use super::window_shelf::{compute_resized_rect_bounded, ResizeDirection, WindowRect};
use crate::icons::{Icon, IconName};
use crate::theme::ConnectThemeContext;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum FloatingPosition {
    #[default]
    Left,
    Right,
    Center,
    Inline,
}

/// Computes the horizontal leftward shift (`>= 0`) needed so a floating window dodges an open
/// right-edge sidebar without pushing its left edge past the safe viewport margin.
pub fn compute_floating_dodge_x(
    win_left: f64,
    win_width: f64,
    viewport_w: f64,
    avoid_right_px: f64,
) -> f64 {
    if avoid_right_px <= 0.0 || viewport_w <= 80.0 {
        return 0.0;
    }
    let overlap = (win_left + win_width) - (viewport_w - avoid_right_px);
    if overlap <= 0.0 {
        return 0.0;
    }
    overlap.min((win_left - 12.0).max(0.0))
}

#[derive(Clone, Copy, PartialEq)]
enum FloatDrag {
    Idle,
    MoveOffset { start_x: f64, start_y: f64, orig_x: f64, orig_y: f64 },
    MoveRect { start_x: f64, start_y: f64, orig_x: f64, orig_y: f64 },
    Resize { dir: ResizeDirection, start_x: f64, start_y: f64, origin: WindowRect },
}

fn touch_xy(evt: &TouchEvent) -> Option<(f64, f64)> {
    evt.data().touches().first().map(|t| { let c = t.client_coordinates(); (c.x, c.y) })
}

#[allow(clippy::too_many_arguments)]
fn step_float_drag(
    mode: FloatDrag,
    cx: f64,
    cy: f64,
    vp: (f64, f64),
    is_inline: bool,
    mut offset_x: Signal<f64>,
    mut offset_y: Signal<f64>,
    mut custom_rect: Signal<Option<WindowRect>>,
    mut user_moved: Signal<bool>,
) {
    let (vw, vh) = vp;
    match mode {
        FloatDrag::Idle => {}
        FloatDrag::MoveOffset { start_x, start_y, orig_x, orig_y } => {
            if (cx - start_x).abs() > 2.0 || (cy - start_y).abs() > 2.0 {
                user_moved.set(true);
            }
            offset_x.set(orig_x + (cx - start_x));
            offset_y.set(orig_y + (cy - start_y));
        }
        FloatDrag::MoveRect { start_x, start_y, orig_x, orig_y } => {
            if (cx - start_x).abs() > 2.0 || (cy - start_y).abs() > 2.0 {
                user_moved.set(true);
            }
            if let Some(mut r) = custom_rect() {
                let min_x = (72.0 - r.width).min(8.0);
                let max_x = if vw > 80.0 { (vw - 72.0).max(8.0) } else { 4000.0 };
                let max_y = if vh > 80.0 { (vh - 64.0).max(8.0) } else { 4000.0 };
                r.x = (orig_x + cx - start_x).clamp(min_x, max_x);
                r.y = (orig_y + cy - start_y).clamp(8.0, max_y);
                custom_rect.set(Some(r));
            }
        }
        FloatDrag::Resize { dir, start_x, start_y, origin } => {
            user_moved.set(true);
            let min_b = if is_inline { 0.0 } else { 8.0 };
            let min_w = if !is_inline && vw > 80.0 {
                220.0_f64.min((vw - 48.0).max(180.0))
            } else {
                200.0
            };
            let max_w = if !is_inline && vw > 80.0 {
                (vw - 16.0).max(min_w)
            } else {
                1200.0
            };
            let max_h = if !is_inline && vh > 100.0 {
                (vh - 24.0).max(160.0)
            } else {
                900.0
            };
            let next = compute_resized_rect_bounded(
                origin,
                dir,
                cx - start_x,
                cy - start_y,
                min_w,
                160.0,
                max_w,
                max_h,
                min_b,
                min_b,
            );
            custom_rect.set(Some(next));
        }
    }
}

#[component]
pub fn FloatingWindow(
    is_open: bool,
    on_close: EventHandler<MouseEvent>,
    title: String,
    #[props(default)] subtitle: Option<String>,
    #[props(default)] icon: Option<IconName>,
    #[props(default)] position: FloatingPosition,
    #[props(default)] anchor_inset: Option<(f64, f64)>,
    #[props(default)] default_size: Option<(f64, f64)>,
    #[props(default)] avoid_right_px: f64,
    #[props(default)] viewport_width: Option<f64>,
    #[props(default = true)] collapsible: bool,
    #[props(default = true)] resizable: bool,
    #[props(default = 52)] z_index: u32,
    #[props(default)] on_focus: Option<EventHandler<()>>,
    #[props(default)] footer: Option<Element>,
    children: Element,
) -> Element {
    let theme_opt = try_use_context::<ConnectThemeContext>();
    let mut collapsed = use_signal(|| false);
    let mut offset_x = use_signal(|| 0.0_f64);
    let offset_y = use_signal(|| 0.0_f64);
    let mut user_moved = use_signal(|| false);
    let mut locked_inset: Signal<Option<(f64, f64)>> = use_signal(|| None);
    let mut custom_rect: Signal<Option<WindowRect>> = use_signal(|| None);
    let mut dom_rect: Signal<Option<WindowRect>> = use_signal(|| None);
    let mut window_el: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let mut vp_dims = use_signal(|| (1280.0_f64, 840.0_f64));
    let mut drag = use_signal(|| FloatDrag::Idle);

    if !is_open {
        return rsx! {};
    }

    let is_collapsed = collapsed();
    let ox = offset_x();
    let oy = offset_y();
    let active_drag = drag();
    let is_dragging = !matches!(active_drag, FloatDrag::Idle);
    let is_inline = position == FloatingPosition::Inline;
    let live_vw = viewport_width.unwrap_or_else(|| vp_dims().0).max(320.0);
    let eff_inset = if user_moved() { locked_inset().or(anchor_inset) } else { anchor_inset };
    let est_w = custom_rect()
        .map(|r| r.width)
        .or_else(|| dom_rect().map(|r| r.width))
        .or_else(|| default_size.map(|(w, _)| w))
        .unwrap_or(400.0)
        .min((live_vw - 24.0).max(200.0));
    let dodge_x = if is_inline || is_dragging || avoid_right_px <= 0.0 {
        0.0
    } else if let Some(r) = custom_rect() {
        compute_floating_dodge_x(r.x, r.width, live_vw, avoid_right_px)
    } else if !user_moved() && position == FloatingPosition::Right && anchor_inset.is_some() {
        0.0
    } else {
        let base_h = eff_inset.map(|(h, _)| h).unwrap_or(20.0_f64.min(live_vw * 0.04));
        let win_left = match position {
            FloatingPosition::Left => base_h + ox,
            FloatingPosition::Right => live_vw - (base_h - ox) - est_w,
            FloatingPosition::Center => (live_vw - est_w) * 0.5 + ox,
            FloatingPosition::Inline => 0.0,
        };
        compute_floating_dodge_x(win_left, est_w, live_vw, avoid_right_px)
    };
    let size_css = match default_size {
        Some((w, h)) if !is_collapsed => format!(
            "width:min({:.0}px,calc(100vw - 24px));height:min({:.0}px,calc(100dvh - 156px));max-height:74dvh;",
            w, h
        ),
        Some((w, _)) => format!("width:min({:.0}px,calc(100vw - 24px));", w),
        None => "width:min(400px,calc(100vw - 36px));max-height:70dvh;".to_string(),
    };
    let shield_cursor = match active_drag {
        FloatDrag::Idle => "",
        FloatDrag::MoveOffset { .. } | FloatDrag::MoveRect { .. } => "var(--cw-cursor-grabbing)",
        FloatDrag::Resize { dir, .. } => dir.cursor(),
    };

    let frame_style = if let Some(r) = custom_rect() {
        let (rw, rh) = (r.width.round(), r.height.round());
        if is_inline {
            let h_css = if is_collapsed { String::new() } else { format!("height:{rh}px;") };
            format!("position:relative;width:{rw}px;{h_css}max-width:100%;border-radius:22px;display:flex;flex-direction:column;")
        } else {
            let (rx, ry) = ((r.x - dodge_x).round(), r.y.round());
            let h_css = if is_collapsed {
                String::new()
            } else {
                format!("height:{rh}px;max-height:calc(100dvh - var(--cw-safe-top, 0px) - var(--cw-safe-bottom, 0px) - 16px);")
            };
            format!(
                "position:fixed;left:{rx}px;top:max({ry}px,calc(8px + var(--cw-safe-top, 0px)));z-index:{z_index};\
                 width:{rw}px;{h_css}max-width:calc(100vw - 16px);border-radius:22px;display:flex;flex-direction:column;"
            )
        }
    } else {
        match position {
            FloatingPosition::Inline => {
                "position:relative;width:min(420px,100%);border-radius:22px;display:flex;flex-direction:column;".to_string()
            }
            FloatingPosition::Left => {
                let (h_expr, b_expr) = match eff_inset {
                    Some((hx, by)) => (format!("{:.1}px", hx + ox - dodge_x), format!("{:.1}px", by - oy)),
                    None => (format!("calc(min(20px, 4vw) + {:.1}px)", ox - dodge_x), format!("calc(36px - {oy:.1}px)")),
                };
                format!(
                    "position:fixed;left:{h_expr};bottom:calc({b_expr} + var(--cw-safe-bottom, 0px));\
                     z-index:{z_index};{size_css}border-radius:22px;display:flex;flex-direction:column;"
                )
            }
            FloatingPosition::Right => {
                let (h_expr, b_expr) = match eff_inset {
                    Some((hx, by)) => (format!("{:.1}px", hx - ox + dodge_x), format!("{:.1}px", by - oy)),
                    None => (format!("calc(min(20px, 4vw) - {:.1}px)", ox - dodge_x), format!("calc(36px - {oy:.1}px)")),
                };
                format!(
                    "position:fixed;right:{h_expr};bottom:calc({b_expr} + var(--cw-safe-bottom, 0px));\
                     z-index:{z_index};{size_css}border-radius:22px;display:flex;flex-direction:column;"
                )
            }
            FloatingPosition::Center => {
                let half_w = default_size.map(|(w, _)| w * 0.5).unwrap_or(200.0);
                format!(
                    "position:fixed;left:calc(50vw - min({half_w:.0}px, 50vw - 12px) + {:.1}px);top:calc(68px + var(--cw-safe-top, 0px) + {oy:.1}px);\
                     z-index:{z_index};{size_css}border-radius:22px;display:flex;flex-direction:column;",
                    ox - dodge_x
                )
            }
        }
    };
    let animate_slide = !is_inline && (anchor_inset.is_some() || avoid_right_px > 0.0);

    let header_border = if is_collapsed { "" } else { "border-bottom:1px solid var(--cw-border);" };
    let header_cursor = if is_inline {
        "cursor:default;"
    } else if matches!(active_drag, FloatDrag::MoveOffset { .. } | FloatDrag::MoveRect { .. }) {
        "cursor:var(--cw-cursor-grabbing);"
    } else {
        "cursor:var(--cw-cursor-grab);"
    };
    let collapse_label = if is_collapsed { "Expand window" } else { "Collapse window" };
    let resize_dirs: &[ResizeDirection] = if is_inline {
        &ResizeDirection::INLINE
    } else {
        &ResizeDirection::ALL
    };

    let mut begin_move = move |cx: f64, cy: f64| {
        if let Some(mut r) = custom_rect() {
            if dodge_x > 0.0 {
                r.x -= dodge_x;
                custom_rect.set(Some(r));
            }
            drag.set(FloatDrag::MoveRect {
                start_x: cx,
                start_y: cy,
                orig_x: r.x,
                orig_y: r.y,
            });
        } else {
            if !user_moved() {
                locked_inset.set(anchor_inset);
            }
            let start_ox = offset_x() - dodge_x;
            if dodge_x > 0.0 {
                offset_x.set(start_ox);
            }
            drag.set(FloatDrag::MoveOffset {
                start_x: cx,
                start_y: cy,
                orig_x: start_ox,
                orig_y: offset_y(),
            });
        }
        if let Some(t) = theme_opt {
            spawn(async move {
                vp_dims.set(t.viewport_size().await);
            });
        }
    };

    rsx! {
        if is_dragging {
            div {
                style: "position:fixed;inset:0;z-index:9999;cursor:{shield_cursor};user-select:none;touch-action:none;",
                onmousemove: move |evt| {
                    if evt.data().held_buttons().is_empty() {
                        drag.set(FloatDrag::Idle);
                        return;
                    }
                    let c = evt.data().client_coordinates();
                    step_float_drag(drag(), c.x, c.y, vp_dims(), is_inline, offset_x, offset_y, custom_rect, user_moved);
                },
                onmouseup: move |_| drag.set(FloatDrag::Idle),
            }
        }

        div {
            role: "dialog",
            aria_label: "{title}",
            "data-dragging": "{is_dragging}",
            "data-floating-animated": "{animate_slide}",
            class: "cw-window cw-anim-pop",
            style: "{frame_style}",
            onmounted: move |evt| {
                let rc = evt.data();
                window_el.set(Some(rc.clone()));
                spawn(async move {
                    if let Some(t) = theme_opt {
                        vp_dims.set(t.viewport_size().await);
                    }
                    if let Ok(dr) = rc.get_client_rect().await {
                        if dr.size.width > 40.0 && dr.size.height > 40.0 {
                            dom_rect.set(Some(WindowRect {
                                x: if is_inline { 0.0 } else { dr.origin.x },
                                y: if is_inline { 0.0 } else { dr.origin.y },
                                width: dr.size.width,
                                height: dr.size.height,
                            }));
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
                if !matches!(drag(), FloatDrag::Idle) {
                    if let Some((cx, cy)) = touch_xy(&evt) {
                        evt.prevent_default();
                        step_float_drag(drag(), cx, cy, vp_dims(), is_inline, offset_x, offset_y, custom_rect, user_moved);
                    }
                }
            },
            ontouchend: move |_| drag.set(FloatDrag::Idle),
            ontouchcancel: move |_| drag.set(FloatDrag::Idle),
            div {
                class: "cw-window-header",
                style: "{header_border}{header_cursor}",
                onmousedown: move |evt| {
                    if let Some(f) = &on_focus {
                        f.call(());
                    }
                    if !is_inline {
                        evt.prevent_default();
                        let c = evt.data().client_coordinates();
                        begin_move(c.x, c.y);
                    }
                },
                ontouchstart: move |evt| {
                    if let Some(f) = &on_focus {
                        f.call(());
                    }
                    if !is_inline {
                        if let Some((cx, cy)) = touch_xy(&evt) {
                            evt.prevent_default();
                            begin_move(cx, cy);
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
                        if !is_collapsed {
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
                    if collapsible {
                        button {
                            r#type: "button",
                            aria_label: "{collapse_label}",
                            title: "{collapse_label}",
                            class: "cw-btn-subtle",
                            style: "width:28px;height:28px;border-radius:999px;display:flex;align-items:center;justify-content:center;cursor:pointer;",
                            onclick: move |_| collapsed.set(!is_collapsed),
                            Icon {
                                name: if is_collapsed { IconName::Plus } else { IconName::Minus },
                                size: 14,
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

            if !is_collapsed {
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

                if resizable {
                    for dir in resize_dirs.iter().copied() {
                        {
                            let d = dir;
                            let mut start_resize = move |cx: f64, cy: f64| {
                                user_moved.set(true);
                                let fallback = custom_rect().or(dom_rect()).unwrap_or(WindowRect {
                                    x: 20.0,
                                    y: 96.0,
                                    width: 320.0,
                                    height: 280.0,
                                });
                                custom_rect.set(Some(fallback));
                                drag.set(FloatDrag::Resize {
                                    dir: d,
                                    start_x: cx,
                                    start_y: cy,
                                    origin: fallback,
                                });
                                if let Some(el) = window_el() {
                                    spawn(async move {
                                        if let Some(t) = theme_opt {
                                            vp_dims.set(t.viewport_size().await);
                                        }
                                        if let Ok(dr) = el.get_client_rect().await {
                                            if dr.size.width > 40.0 && dr.size.height > 40.0 {
                                                let synced = WindowRect {
                                                    x: if is_inline { 0.0 } else { dr.origin.x },
                                                    y: if is_inline { 0.0 } else { dr.origin.y },
                                                    width: dr.size.width,
                                                    height: dr.size.height,
                                                };
                                                dom_rect.set(Some(synced));
                                                if matches!(drag(), FloatDrag::Resize { .. }) {
                                                    custom_rect.set(Some(synced));
                                                    drag.set(FloatDrag::Resize {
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
                            };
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
                                        let c = evt.data().client_coordinates();
                                        start_resize(c.x, c.y);
                                    },
                                    ontouchstart: move |evt| {
                                        evt.stop_propagation();
                                        evt.prevent_default();
                                        if let Some(f) = &on_focus {
                                            f.call(());
                                        }
                                        if let Some((cx, cy)) = touch_xy(&evt) {
                                            start_resize(cx, cy);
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
