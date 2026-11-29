use std::f64::consts::{FRAC_PI_2, TAU};

use dioxus::prelude::*;

use crate::icons::{Icon, IconName};
use crate::theme::use_connect_theme;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PieSliceItem {
    pub id: String,
    pub label: String,
    pub icon: Option<IconName>,
    pub shortcut: Option<String>,
    pub danger: bool,
}

impl PieSliceItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            shortcut: None,
            danger: false,
        }
    }

    pub fn with_icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn with_shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }
}

/// Computes an annular SVG sector path centered at `(cx, cy)` with a subtle radial gap.
pub fn compute_pie_wedge_path(
    index: usize,
    count: usize,
    cx: f64,
    cy: f64,
    inner_r: f64,
    outer_r: f64,
) -> String {
    let n = count.max(2) as f64;
    let step = TAU / n;
    let gap = 0.032_f64.min(step * 0.12);
    let start = -FRAC_PI_2 - step * 0.5 + (index as f64) * step + gap;
    let end = -FRAC_PI_2 - step * 0.5 + ((index + 1) as f64) * step - gap;

    let (sx_out, sy_out) = (cx + outer_r * start.cos(), cy + outer_r * start.sin());
    let (ex_out, ey_out) = (cx + outer_r * end.cos(), cy + outer_r * end.sin());
    let (ex_in, ey_in) = (cx + inner_r * end.cos(), cy + inner_r * end.sin());
    let (sx_in, sy_in) = (cx + inner_r * start.cos(), cy + inner_r * start.sin());
    let large = if end - start > std::f64::consts::PI { 1 } else { 0 };

    format!(
        "M {sx_out:.2} {sy_out:.2} A {outer_r:.2} {outer_r:.2} 0 {large} 1 {ex_out:.2} {ey_out:.2} \
         L {ex_in:.2} {ey_in:.2} A {inner_r:.2} {inner_r:.2} 0 {large} 0 {sx_in:.2} {sy_in:.2} Z"
    )
}

/// Computes `(x, y)` center position for a slice icon/label at radius `label_r`.
pub fn compute_pie_label_pos(index: usize, count: usize, cx: f64, cy: f64, label_r: f64) -> (f64, f64) {
    let n = count.max(2) as f64;
    let step = TAU / n;
    let mid = -FRAC_PI_2 + (index as f64) * step;
    (cx + label_r * mid.cos(), cy + label_r * mid.sin())
}

/// Maps a cursor offset `(dx, dy)` relative to the pie center to a slice index (`0..count`),
/// returning `None` inside `deadzone_r`.
pub fn hit_test_pie_sector(dx: f64, dy: f64, count: usize, deadzone_r: f64) -> Option<usize> {
    if count == 0 || dx.hypot(dy) < deadzone_r {
        return None;
    }
    let n = count.max(1) as f64;
    let step = TAU / n;
    let angle = (dy.atan2(dx) + FRAC_PI_2 + step * 0.5).rem_euclid(TAU);
    Some(((angle / step).floor() as usize).min(count - 1))
}

#[component]
pub fn RadialPieMenu(
    is_open: bool,
    center: (f64, f64),
    slices: Vec<PieSliceItem>,
    on_select: EventHandler<String>,
    on_close: EventHandler<()>,
) -> Element {
    let theme = use_connect_theme();
    let mut vp_size = use_signal(|| (1280.0_f64, 840.0_f64));
    let mut hovered_idx: Signal<Option<usize>> = use_signal(|| None);

    use_effect(use_reactive!(|(is_open, center)| {
        let _ = center;
        if is_open {
            spawn(async move {
                vp_size.set(theme.viewport_size().await);
            });
        }
    }));

    if !is_open || slices.is_empty() {
        return rsx! {};
    }

    let size = 236.0_f64;
    let half = size * 0.5;
    let inner_r = 42.0;
    let outer_r = 108.0;
    let label_r = 76.0;
    let count = slices.len();
    let (vw, vh) = vp_size();
    let max_left = (vw - size - 8.0).max(8.0);
    let max_top = (vh - size - 8.0).max(8.0);
    let left = (center.0 - half).clamp(8.0, max_left);
    let top = (center.1 - half).clamp(8.0, max_top);
    let active_slice = hovered_idx().and_then(|i| slices.get(i));
    let hub_title = active_slice
        .map(|s| s.label.as_str())
        .unwrap_or("Cancel");
    let hub_sub = active_slice
        .and_then(|s| s.shortcut.as_deref())
        .unwrap_or("Esc / Click");
    let slices_touch = slices.clone();

    rsx! {
        div {
            class: "cw-backdrop-dismiss",
            style: "z-index:9300;",
            onmousemove: move |evt| {
                let c = evt.data().client_coordinates();
                let dx = c.x - (left + half);
                let dy = c.y - (top + half);
                if dx.hypot(dy) <= outer_r + 28.0 {
                    hovered_idx.set(hit_test_pie_sector(dx, dy, count, inner_r * 0.85));
                } else {
                    hovered_idx.set(None);
                }
            },
            onclick: move |_| {
                if let Some(idx) = hovered_idx() {
                    if let Some(sl) = slices.get(idx) {
                        on_select.call(sl.id.clone());
                    }
                }
                hovered_idx.set(None);
                on_close.call(());
            },
            oncontextmenu: move |evt| {
                evt.prevent_default();
                hovered_idx.set(None);
                on_close.call(());
            },
        }

        div {
            role: "menu",
            aria_label: "Radial quick action menu",
            class: "cw-radial-menu cw-anim-pop",
            style: "left:clamp(8px,{left:.1}px,calc(100vw - {size:.0}px - 8px));\
                    top:clamp(calc(var(--cw-safe-top, 0px) + 8px),{top:.1}px,calc(100dvh - {size:.0}px - 8px));\
                    width:{size:.0}px;height:{size:.0}px;touch-action:none;",
            onmousemove: move |evt| {
                let c = evt.data().client_coordinates();
                let dx = c.x - (left + half);
                let dy = c.y - (top + half);
                hovered_idx.set(hit_test_pie_sector(dx, dy, count, inner_r * 0.85));
            },
            ontouchmove: move |evt| {
                if let Some(t) = evt.data().touches().first() {
                    evt.prevent_default();
                    let c = t.client_coordinates();
                    let dx = c.x - (left + half);
                    let dy = c.y - (top + half);
                    hovered_idx.set(hit_test_pie_sector(dx, dy, count, inner_r * 0.85));
                }
            },
            ontouchend: move |_| {
                if let Some(idx) = hovered_idx() {
                    if let Some(sl) = slices_touch.get(idx) {
                        on_select.call(sl.id.clone());
                    }
                    hovered_idx.set(None);
                    on_close.call(());
                }
            },

            div {
                aria_hidden: "true",
                class: "cw-radial-backdrop",
            }

            svg {
                "aria-label": "Radial pie wedges",
                view_box: "0 0 {size} {size}",
                class: "cw-radial-svg",
                for (i, sl) in slices.iter().enumerate() {
                    {
                        let d = compute_pie_wedge_path(i, count, half, half, inner_r, outer_r);
                        let is_hov = hovered_idx() == Some(i);
                        let sid = sl.id.clone();
                        rsx! {
                            path {
                                key: "wedge-{sl.id}",
                                d: "{d}",
                                "data-hovered": "{is_hov}",
                                "data-danger": "{sl.danger}",
                                class: "cw-radial-wedge",
                                onclick: move |evt| {
                                    evt.stop_propagation();
                                    on_select.call(sid.clone());
                                    hovered_idx.set(None);
                                    on_close.call(());
                                },
                            }
                        }
                    }
                }
            }

            for (i, sl) in slices.iter().enumerate() {
                {
                    let (lx, ly) = compute_pie_label_pos(i, count, half, half, label_r);
                    let is_hov = hovered_idx() == Some(i);
                    let sid = sl.id.clone();
                    rsx! {
                        button {
                            key: "lbl-{sl.id}",
                            r#type: "button",
                            role: "menuitem",
                            aria_label: "{sl.label}",
                            "data-hovered": "{is_hov}",
                            "data-danger": "{sl.danger}",
                            class: "cw-radial-slice-label",
                            style: "left:{lx:.1}px;top:{ly:.1}px;",
                            onclick: move |evt| {
                                evt.stop_propagation();
                                on_select.call(sid.clone());
                                hovered_idx.set(None);
                                on_close.call(());
                            },
                            if let Some(ic) = sl.icon {
                                Icon { name: ic, size: 15 }
                            }
                            span { class: "cw-radial-slice-text", "{sl.label}" }
                        }
                    }
                }
            }

            button {
                r#type: "button",
                aria_label: "Close radial menu",
                class: "cw-radial-hub cw-flyout",
                onclick: move |evt| {
                    evt.stop_propagation();
                    hovered_idx.set(None);
                    on_close.call(());
                },
                span { class: "cw-text-xs cw-text-fg cw-truncate", style: "font-weight:700;max-width:72px;", "{hub_title}" }
                span { class: "cw-mono cw-text-muted", style: "font-size:9.5px;", "{hub_sub}" }
            }
        }
    }
}

#[component]
pub fn RadialPieMenuArea(
    slices: Vec<PieSliceItem>,
    on_select: EventHandler<String>,
    children: Element,
) -> Element {
    let theme = use_connect_theme();
    let mut open_at: Signal<Option<(f64, f64)>> = use_signal(|| None);

    rsx! {
        div {
            class: "cw-w-full",
            oncontextmenu: move |evt| {
                evt.prevent_default();
                let c = evt.data().client_coordinates();
                spawn(async move {
                    let (vw, vh) = theme.viewport_size().await;
                    let cx = c.x.clamp(128.0, (vw - 128.0).max(128.0));
                    let cy = c.y.clamp(128.0, (vh - 128.0).max(128.0));
                    open_at.set(Some((cx, cy)));
                });
            },
            {children}
        }
        RadialPieMenu {
            is_open: open_at().is_some(),
            center: open_at().unwrap_or((320.0, 240.0)),
            slices,
            on_select: move |id| on_select.call(id),
            on_close: move |_| open_at.set(None),
        }
    }
}
