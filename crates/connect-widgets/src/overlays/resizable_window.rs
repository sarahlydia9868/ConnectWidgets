use dioxus::prelude::*;

use crate::icons::{Icon, IconName};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ResizeDirection {
    N,
    S,
    E,
    W,
    Ne,
    Nw,
    Se,
    Sw,
}

impl ResizeDirection {
    pub const ALL: [Self; 8] = [
        Self::N,
        Self::S,
        Self::W,
        Self::E,
        Self::Nw,
        Self::Ne,
        Self::Sw,
        Self::Se,
    ];

    pub const INLINE: [Self; 3] = [Self::E, Self::S, Self::Se];

    pub const fn handle_class(self) -> &'static str {
        match self {
            Self::N => "cw-resize-handle cw-rh-n",
            Self::S => "cw-resize-handle cw-rh-s",
            Self::W => "cw-resize-handle cw-rh-w",
            Self::E => "cw-resize-handle cw-rh-e",
            Self::Nw => "cw-resize-handle cw-rh-nw",
            Self::Ne => "cw-resize-handle cw-rh-ne",
            Self::Sw => "cw-resize-handle cw-rh-sw",
            Self::Se => "cw-resize-handle cw-rh-se",
        }
    }

    pub const fn cursor(self) -> &'static str {
        match self {
            Self::N | Self::S => "ns-resize",
            Self::E | Self::W => "ew-resize",
            Self::Nw | Self::Se => "nwse-resize",
            Self::Ne | Self::Sw => "nesw-resize",
        }
    }

    pub const fn aria_label(self) -> &'static str {
        match self {
            Self::N => "Resize north",
            Self::S => "Resize south",
            Self::W => "Resize west",
            Self::E => "Resize east",
            Self::Nw => "Resize northwest",
            Self::Ne => "Resize northeast",
            Self::Sw => "Resize southwest",
            Self::Se => "Resize southeast",
        }
    }

    const fn has_east(self) -> bool {
        matches!(self, Self::E | Self::Ne | Self::Se)
    }

    const fn has_west(self) -> bool {
        matches!(self, Self::W | Self::Nw | Self::Sw)
    }

    const fn has_south(self) -> bool {
        matches!(self, Self::S | Self::Se | Self::Sw)
    }

    const fn has_north(self) -> bool {
        matches!(self, Self::N | Self::Ne | Self::Nw)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct WindowRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Default for WindowRect {
    fn default() -> Self {
        Self {
            x: 160.0,
            y: 110.0,
            width: 500.0,
            height: 360.0,
        }
    }
}

pub fn compute_resized_rect(
    origin: WindowRect,
    dir: ResizeDirection,
    dx: f64,
    dy: f64,
    min_width: f64,
    min_height: f64,
    max_width: f64,
    max_height: f64,
) -> WindowRect {
    compute_resized_rect_bounded(
        origin, dir, dx, dy, min_width, min_height, max_width, max_height, 12.0, 12.0,
    )
}

#[allow(clippy::too_many_arguments)]
fn compute_resized_rect_bounded(
    origin: WindowRect,
    dir: ResizeDirection,
    dx: f64,
    dy: f64,
    min_width: f64,
    min_height: f64,
    max_width: f64,
    max_height: f64,
    min_x: f64,
    min_y: f64,
) -> WindowRect {
    let mut rect = origin;

    if dir.has_east() {
        rect.width = (origin.width + dx).clamp(min_width, max_width);
    }
    if dir.has_south() {
        rect.height = (origin.height + dy).clamp(min_height, max_height);
    }
    if dir.has_west() {
        let right_edge = origin.x + origin.width;
        let max_left_w = max_width.min((right_edge - min_x).max(min_width));
        rect.width = (origin.width - dx).clamp(min_width, max_left_w);
        rect.x = right_edge - rect.width;
    }
    if dir.has_north() {
        let bottom_edge = origin.y + origin.height;
        let max_top_h = max_height.min((bottom_edge - min_y).max(min_height));
        rect.height = (origin.height - dy).clamp(min_height, max_top_h);
        rect.y = bottom_edge - rect.height;
    }

    rect
}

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

fn apply_drag_step(
    state: DragAction,
    cx: f64,
    cy: f64,
    mut rect: Signal<WindowRect>,
    min_bound: f64,
    min_width: f64,
    min_height: f64,
    max_width: f64,
    max_height: f64,
) {
    match state {
        DragAction::Move { start_x, start_y, orig_x, orig_y } => {
            let mut cur = rect();
            cur.x = (orig_x + cx - start_x).max(min_bound);
            cur.y = (orig_y + cy - start_y).max(min_bound);
            rect.set(cur);
        }
        DragAction::Resize { dir, start_x, start_y, origin } => {
            rect.set(compute_resized_rect_bounded(
                origin,
                dir,
                cx - start_x,
                cy - start_y,
                min_width,
                min_height,
                max_width,
                max_height,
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
    #[props(default = false)] show_size_badge: bool,
    #[props(default = false)] inline_mode: bool,
    #[props(default = 54)] z_index: u32,
    #[props(default)] on_focus: Option<EventHandler<()>>,
    #[props(default)] footer: Option<Element>,
    children: Element,
) -> Element {
    let mut rect = use_signal(|| default_rect);
    let mut pre_max = use_signal(|| default_rect);
    let mut maximized = use_signal(|| false);
    let mut minimized = use_signal(|| false);
    let mut drag = use_signal(|| DragAction::Idle);

    if !is_open {
        return rsx! {};
    }

    let r = rect();
    let is_max = maximized();
    let is_min = minimized();
    let active_drag = drag();
    let shield_cursor = match active_drag {
        DragAction::Idle => "",
        DragAction::Move { .. } => "grabbing",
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
            "position:fixed;inset:14px;z-index:{z_index};border-radius:18px;display:flex;flex-direction:column;"
        )
    } else if is_min {
        format!(
            "position:fixed;left:{}px;top:{}px;width:{}px;max-width:calc(100vw - 24px);z-index:{z_index};\
             border-radius:22px;display:flex;flex-direction:column;",
            r.x.round(),
            r.y.round(),
            r.width.round()
        )
    } else {
        format!(
            "position:fixed;left:{}px;top:{}px;width:{}px;height:{}px;max-width:calc(100vw - 24px);\
             z-index:{z_index};border-radius:22px;display:flex;flex-direction:column;",
            r.x.round(),
            r.y.round(),
            r.width.round(),
            r.height.round()
        )
    };

    let size_text = format!("{} × {}", r.width.round() as i32, r.height.round() as i32);
    let header_border = if is_min { "" } else { "border-bottom:1px solid var(--cw-border);" };
    let header_cursor = if is_max || inline_mode { "cursor:default;" } else { "cursor:grab;" };
    let min_label = if is_min { "Expand window" } else { "Minimize window" };
    let max_label = if is_max { "Restore window" } else { "Maximize window" };
    let resize_dirs: &[ResizeDirection] = if inline_mode {
        &ResizeDirection::INLINE
    } else {
        &ResizeDirection::ALL
    };

    rsx! {
        if !matches!(active_drag, DragAction::Idle) {
            div {
                style: "position:fixed;inset:0;z-index:9999;cursor:{shield_cursor};user-select:none;touch-action:none;",
                onmousemove: move |evt| {
                    if evt.data().held_buttons().is_empty() {
                        drag.set(DragAction::Idle);
                        return;
                    }
                    let (cx, cy) = mouse_xy(&evt);
                    apply_drag_step(drag(), cx, cy, rect, min_bound, min_width, min_height, max_width, max_height);
                },
                onmouseup: move |_| drag.set(DragAction::Idle),
                ontouchmove: move |evt| {
                    if let Some((cx, cy)) = touch_xy(&evt) {
                        apply_drag_step(drag(), cx, cy, rect, min_bound, min_width, min_height, max_width, max_height);
                    }
                },
                ontouchend: move |_| drag.set(DragAction::Idle),
                ontouchcancel: move |_| drag.set(DragAction::Idle),
            }
        }

        div {
            role: "dialog",
            aria_label: "{title}",
            class: "cw-window cw-anim-pop",
            style: "{frame_style}",
            onmousedown: move |_| {
                if let Some(f) = &on_focus {
                    f.call(());
                }
            },
            div {
                class: "cw-window-header",
                style: "{header_border}{header_cursor}",
                onmousedown: move |evt| {
                    if let Some(f) = &on_focus {
                        f.call(());
                    }
                    if !maximized() && !inline_mode {
                        let (cx, cy) = mouse_xy(&evt);
                        let cur = rect();
                        drag.set(DragAction::Move {
                            start_x: cx,
                            start_y: cy,
                            orig_x: cur.x,
                            orig_y: cur.y,
                        });
                    }
                },
                ontouchstart: move |evt| {
                    if let Some(f) = &on_focus {
                        f.call(());
                    }
                    if !maximized() && !inline_mode {
                        if let Some((cx, cy)) = touch_xy(&evt) {
                            let cur = rect();
                            drag.set(DragAction::Move {
                                start_x: cx,
                                start_y: cy,
                                orig_x: cur.x,
                                orig_y: cur.y,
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
                    if minimizable {
                        button {
                            r#type: "button",
                            aria_label: "{min_label}",
                            title: "{min_label}",
                            class: "cw-btn-subtle",
                            style: "width:28px;height:28px;border-radius:999px;display:flex;align-items:center;justify-content:center;cursor:pointer;",
                            onclick: move |_| minimized.set(!is_min),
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
                                        if let Some(f) = &on_focus {
                                            f.call(());
                                        }
                                        if let Some((cx, cy)) = touch_xy(&evt) {
                                            drag.set(DragAction::Resize {
                                                dir: d,
                                                start_x: cx,
                                                start_y: cy,
                                                origin: rect(),
                                            });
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
