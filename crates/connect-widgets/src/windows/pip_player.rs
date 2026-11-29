use dioxus::prelude::*;

use crate::icons::{Icon, IconName};
use crate::theme::use_connect_theme;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum PipCorner {
    TopLeft,
    TopRight,
    BottomLeft,
    #[default]
    BottomRight,
}

impl PipCorner {
    pub const fn short_label(self) -> &'static str {
        match self {
            Self::TopLeft => "TL",
            Self::TopRight => "TR",
            Self::BottomLeft => "BL",
            Self::BottomRight => "BR",
        }
    }

    pub const fn position_css(self) -> &'static str {
        match self {
            Self::TopLeft => "left:22px;top:76px;",
            Self::TopRight => "right:22px;top:76px;",
            Self::BottomLeft => "left:22px;bottom:24px;",
            Self::BottomRight => "right:22px;bottom:24px;",
        }
    }
}

/// Resolves the nearest viewport corner for Picture-in-Picture magnetic snapping.
pub fn nearest_pip_corner(cx: f64, cy: f64, viewport_w: f64, viewport_h: f64) -> PipCorner {
    let is_right = cx >= viewport_w.max(320.0) * 0.5;
    let is_bottom = cy >= viewport_h.max(240.0) * 0.5;
    match (is_right, is_bottom) {
        (false, false) => PipCorner::TopLeft,
        (true, false) => PipCorner::TopRight,
        (false, true) => PipCorner::BottomLeft,
        (true, true) => PipCorner::BottomRight,
    }
}

#[component]
pub fn PipMiniPlayer(
    is_open: bool,
    title: String,
    #[props(default)] default_corner: PipCorner,
    on_close: EventHandler<()>,
    children: Element,
) -> Element {
    let theme = use_connect_theme();
    let mut corner = use_signal(|| default_corner);
    let mut ghost = use_signal(|| false);
    let mut drag_pt: Signal<Option<(f64, f64)>> = use_signal(|| None);
    let mut vp_dims = use_signal(|| (1280.0_f64, 840.0_f64));

    if !is_open {
        return rsx! {};
    }

    let cur_corner = corner();
    let is_ghost = ghost();
    let is_dragging = drag_pt().is_some();
    let header_cursor = if is_dragging {
        "cursor:var(--cw-cursor-grabbing);"
    } else {
        "cursor:var(--cw-cursor-grab);"
    };
    let pos_style = match drag_pt() {
        Some((x, y)) => format!("left:{:.0}px;top:{:.0}px;", (x - 134.0).max(8.0), (y - 20.0).max(8.0)),
        None => cur_corner.position_css().to_string(),
    };

    rsx! {
        if is_dragging {
            div {
                style: "position:fixed;inset:0;z-index:9999;cursor:var(--cw-cursor-grabbing);user-select:none;touch-action:none;",
                onmousemove: move |evt| {
                    if evt.data().held_buttons().is_empty() {
                        drag_pt.set(None);
                        return;
                    }
                    let c = evt.data().client_coordinates();
                    drag_pt.set(Some((c.x, c.y)));
                },
                onmouseup: move |evt| {
                    let c = evt.data().client_coordinates();
                    let (vw, vh) = vp_dims();
                    corner.set(nearest_pip_corner(c.x, c.y, vw, vh));
                    drag_pt.set(None);
                },
            }
        }

        div {
            role: "dialog",
            aria_label: "Picture in picture mini window",
            "data-ghost": "{is_ghost}",
            "data-dragging": "{is_dragging}",
            "data-snapped": "{!is_dragging}",
            class: "cw-window cw-pip-window cw-anim-pop",
            style: "{pos_style}",
            ontouchmove: move |evt| {
                if drag_pt().is_some() {
                    if let Some(t) = evt.data().touches().first() {
                        let c = t.client_coordinates();
                        drag_pt.set(Some((c.x, c.y)));
                    }
                }
            },
            ontouchend: move |_| {
                if let Some((cx, cy)) = drag_pt() {
                    let (vw, vh) = vp_dims();
                    corner.set(nearest_pip_corner(cx, cy, vw, vh));
                    drag_pt.set(None);
                }
            },
            ontouchcancel: move |_| {
                if drag_pt().is_some() {
                    drag_pt.set(None);
                }
            },
            div {
                class: "cw-pip-header",
                style: "{header_cursor}",
                onmousedown: move |evt| {
                    evt.prevent_default();
                    let c = evt.data().client_coordinates();
                    drag_pt.set(Some((c.x, c.y)));
                    spawn(async move {
                        vp_dims.set(theme.viewport_size().await);
                    });
                },
                ontouchstart: move |evt| {
                    if let Some(t) = evt.data().touches().first() {
                        let c = t.client_coordinates();
                        drag_pt.set(Some((c.x, c.y)));
                        spawn(async move {
                            vp_dims.set(theme.viewport_size().await);
                        });
                    }
                },
                div {
                    class: "cw-row cw-truncate",
                    style: "gap:6px;",
                    span {
                        class: "cw-mono cw-text-accent",
                        style: "font-size:10px;font-weight:800;padding:1px 5px;border-radius:5px;background:rgba(var(--cw-accent-rgb),0.18);",
                        "{cur_corner.short_label()}"
                    }
                    span { class: "cw-text-xs cw-text-fg cw-truncate", style: "font-weight:700;", "{title}" }
                }
                div {
                    class: "cw-row",
                    style: "gap:3px;",
                    onmousedown: move |evt| evt.stop_propagation(),
                    ontouchstart: move |evt| evt.stop_propagation(),
                    button {
                        r#type: "button",
                        aria_label: "Toggle PiP peek mode",
                        class: if is_ghost { "cw-btn-accent" } else { "cw-btn-subtle" },
                        style: "width:24px;height:24px;border-radius:999px;display:inline-flex;align-items:center;justify-content:center;cursor:pointer;",
                        onclick: move |_| ghost.set(!is_ghost),
                        Icon { name: if is_ghost { IconName::EyeOff } else { IconName::Eye }, size: 12 }
                    }
                    button {
                        r#type: "button",
                        aria_label: "Close PiP window",
                        class: "cw-btn-subtle",
                        style: "width:24px;height:24px;border-radius:999px;display:inline-flex;align-items:center;justify-content:center;cursor:pointer;",
                        onclick: move |_| on_close.call(()),
                        Icon { name: IconName::X, size: 12 }
                    }
                }
            }
            div {
                class: "cw-pip-body",
                {children}
            }
        }
    }
}
