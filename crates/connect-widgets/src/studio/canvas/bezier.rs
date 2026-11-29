use std::rc::Rc;

use dioxus::prelude::*;

use crate::icons::IconName;
use crate::inputs::{Button, ButtonVariant, ControlSize};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct CubicBezierCurve {
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
}

impl Default for CubicBezierCurve {
    fn default() -> Self {
        Self::new(0.22, 1.0, 0.36, 1.0)
    }
}

impl CubicBezierCurve {
    pub const fn new(x1: f64, y1: f64, x2: f64, y2: f64) -> Self {
        Self { x1, y1, x2, y2 }
    }

    pub fn clamped(self) -> Self {
        Self {
            x1: self.x1.clamp(0.0, 1.0),
            y1: self.y1.clamp(-0.35, 1.35),
            x2: self.x2.clamp(0.0, 1.0),
            y2: self.y2.clamp(-0.35, 1.35),
        }
    }

    pub fn to_css_string(self) -> String {
        let c = self.clamped();
        format!(
            "cubic-bezier({:.2}, {:.2}, {:.2}, {:.2})",
            c.x1, c.y1, c.x2, c.y2
        )
    }

    /// Evaluates normalized output `y` at normalized time progress `x` (`0.0..=1.0`).
    pub fn sample_y(self, progress_x: f64) -> f64 {
        let c = self.clamped();
        let x = progress_x.clamp(0.0, 1.0);
        if x <= 0.0 {
            return 0.0;
        }
        if x >= 1.0 {
            return 1.0;
        }
        let mut lo = 0.0_f64;
        let mut hi = 1.0_f64;
        let mut t = x;
        for _ in 0..16 {
            let bx = cubic_coord(t, c.x1, c.x2);
            if (bx - x).abs() < 1e-5 {
                break;
            }
            if bx < x {
                lo = t;
            } else {
                hi = t;
            }
            t = (lo + hi) * 0.5;
        }
        cubic_coord(t, c.y1, c.y2)
    }
}

fn cubic_coord(t: f64, p1: f64, p2: f64) -> f64 {
    let inv = 1.0 - t;
    3.0 * inv * inv * t * p1 + 3.0 * inv * t * t * p2 + t * t * t
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct BezierPreset {
    pub id: &'static str,
    pub label: &'static str,
    pub curve: CubicBezierCurve,
}

pub const BEZIER_PRESETS: [BezierPreset; 6] = [
    BezierPreset {
        id: "linear",
        label: "Linear",
        curve: CubicBezierCurve::new(0.0, 0.0, 1.0, 1.0),
    },
    BezierPreset {
        id: "ease-out",
        label: "Ease Out",
        curve: CubicBezierCurve::new(0.22, 1.0, 0.36, 1.0),
    },
    BezierPreset {
        id: "ease-in",
        label: "Ease In",
        curve: CubicBezierCurve::new(0.55, 0.06, 0.68, 0.19),
    },
    BezierPreset {
        id: "ease-in-out",
        label: "In-Out",
        curve: CubicBezierCurve::new(0.65, 0.0, 0.35, 1.0),
    },
    BezierPreset {
        id: "spring",
        label: "Overshoot",
        curve: CubicBezierCurve::new(0.34, 1.32, 0.64, 1.0),
    },
    BezierPreset {
        id: "snap",
        label: "Snap",
        curve: CubicBezierCurve::new(0.08, 0.96, 0.18, 1.0),
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum ActivePoint {
    None,
    P1,
    P2,
}

const PLOT_MIN: f64 = 32.0;
const PLOT_MAX: f64 = 188.0;
const PLOT_SPAN: f64 = PLOT_MAX - PLOT_MIN;

fn to_svg_xy(nx: f64, ny: f64) -> (f64, f64) {
    (PLOT_MIN + nx * PLOT_SPAN, PLOT_MAX - ny * PLOT_SPAN)
}

fn from_pointer_to_norm(cx: f64, cy: f64, rect_ox: f64, rect_oy: f64, rect_w: f64, rect_h: f64) -> (f64, f64) {
    let sx = ((cx - rect_ox) / rect_w.max(1.0)) * 220.0;
    let sy = ((cy - rect_oy) / rect_h.max(1.0)) * 220.0;
    let nx = ((sx - PLOT_MIN) / PLOT_SPAN).clamp(0.0, 1.0);
    let ny = ((PLOT_MAX - sy) / PLOT_SPAN).clamp(-0.35, 1.35);
    ((nx * 100.0).round() / 100.0, (ny * 100.0).round() / 100.0)
}

#[component]
pub fn CubicBezierEditor(
    #[props(default)] value: CubicBezierCurve,
    #[props(default)] on_change: Option<EventHandler<CubicBezierCurve>>,
    #[props(default = true)] show_presets: bool,
    #[props(default = true)] show_preview: bool,
) -> Element {
    let normalized = value.clamped();
    let mut prev_prop = use_signal(|| normalized);
    let mut live_curve = use_signal(|| normalized);
    let mut active_pt = use_signal(|| ActivePoint::None);
    let mut svg_el: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let mut svg_bounds: Signal<Option<(f64, f64, f64, f64)>> = use_signal(|| None);
    let mut preview_end = use_signal(|| false);

    if *prev_prop.peek() != normalized {
        prev_prop.set(normalized);
        live_curve.set(normalized);
    }

    let c = live_curve();
    let (x0, y0) = to_svg_xy(0.0, 0.0);
    let (x3, y3) = to_svg_xy(1.0, 1.0);
    let (p1x, p1y) = to_svg_xy(c.x1, c.y1);
    let (p2x, p2y) = to_svg_xy(c.x2, c.y2);
    let css_fn = c.to_css_string();
    let dragging = active_pt() != ActivePoint::None;
    let dot_left = if preview_end() { "calc(100% - 18px)" } else { "4px" };

    rsx! {
        if dragging {
            div {
                style: "position:fixed;inset:0;z-index:9999;cursor:var(--cw-cursor-grabbing);user-select:none;touch-action:none;",
                onmousemove: move |evt| {
                    if evt.data().held_buttons().is_empty() {
                        active_pt.set(ActivePoint::None);
                        return;
                    }
                    if let Some((ox, oy, rw, rh)) = svg_bounds() {
                        let coords = evt.data().client_coordinates();
                        let (nx, ny) = from_pointer_to_norm(coords.x, coords.y, ox, oy, rw, rh);
                        let mut next = live_curve();
                        match active_pt() {
                            ActivePoint::P1 => {
                                next.x1 = nx;
                                next.y1 = ny;
                            }
                            ActivePoint::P2 => {
                                next.x2 = nx;
                                next.y2 = ny;
                            }
                            ActivePoint::None => return,
                        }
                        live_curve.set(next);
                        if let Some(cb) = &on_change {
                            cb.call(next);
                        }
                    }
                },
                onmouseup: move |_| active_pt.set(ActivePoint::None),
            }
        }

        div {
            class: "cw-bezier-card",
            div {
                class: "cw-bezier-layout",
                div {
                    class: "cw-bezier-graph-wrap",
                    onmounted: move |evt| {
                        let rc = evt.data();
                        svg_el.set(Some(rc.clone()));
                        spawn(async move {
                            if let Ok(r) = rc.get_client_rect().await {
                                svg_bounds.set(Some((r.origin.x, r.origin.y, r.size.width, r.size.height)));
                            }
                        });
                    },
                    ontouchmove: move |evt| {
                        if active_pt() != ActivePoint::None {
                            if let (Some((ox, oy, rw, rh)), Some(t)) = (svg_bounds(), evt.data().touches().first()) {
                                evt.prevent_default();
                                let coords = t.client_coordinates();
                                let (nx, ny) = from_pointer_to_norm(coords.x, coords.y, ox, oy, rw, rh);
                                let mut next = live_curve();
                                match active_pt() {
                                    ActivePoint::P1 => {
                                        next.x1 = nx;
                                        next.y1 = ny;
                                    }
                                    ActivePoint::P2 => {
                                        next.x2 = nx;
                                        next.y2 = ny;
                                    }
                                    ActivePoint::None => return,
                                }
                                live_curve.set(next);
                                if let Some(cb) = &on_change {
                                    cb.call(next);
                                }
                            }
                        }
                    },
                    ontouchend: move |_| active_pt.set(ActivePoint::None),
                    ontouchcancel: move |_| active_pt.set(ActivePoint::None),
                    svg {
                        xmlns: "http://www.w3.org/2000/svg",
                        view_box: "0 0 220 220",
                        "aria-label": "Cubic bezier curve editor",
                        class: "cw-bezier-svg",
                        rect {
                            x: "{PLOT_MIN}",
                            y: "{PLOT_MIN}",
                            width: "{PLOT_SPAN}",
                            height: "{PLOT_SPAN}",
                            rx: "8",
                            fill: "rgba(128,128,128,0.06)",
                            stroke: "var(--cw-border)",
                            stroke_width: "1",
                        }
                        line {
                            x1: "{x0:.1}",
                            y1: "{y0:.1}",
                            x2: "{x3:.1}",
                            y2: "{y3:.1}",
                            stroke: "var(--cw-border-strong)",
                            stroke_dasharray: "4 4",
                            stroke_width: "1.2",
                        }
                        line {
                            x1: "{x0:.1}",
                            y1: "{y0:.1}",
                            x2: "{p1x:.1}",
                            y2: "{p1y:.1}",
                            stroke: "var(--cw-text-muted)",
                            stroke_width: "1.5",
                        }
                        line {
                            x1: "{x3:.1}",
                            y1: "{y3:.1}",
                            x2: "{p2x:.1}",
                            y2: "{p2y:.1}",
                            stroke: "var(--cw-text-muted)",
                            stroke_width: "1.5",
                        }
                        path {
                            d: "M {x0:.1} {y0:.1} C {p1x:.1} {p1y:.1}, {p2x:.1} {p2y:.1}, {x3:.1} {y3:.1}",
                            fill: "none",
                            stroke: "var(--cw-accent-primary)",
                            stroke_width: "3",
                            stroke_linecap: "round",
                        }
                        circle { cx: "{x0:.1}", cy: "{y0:.1}", r: "4", fill: "var(--cw-text-muted)" }
                        circle { cx: "{x3:.1}", cy: "{y3:.1}", r: "4", fill: "var(--cw-text-muted)" }
                    }

                    button {
                        r#type: "button",
                        aria_label: "Control point P1",
                        class: "cw-bezier-handle",
                        style: "left:{(p1x / 220.0) * 100.0:.2}%;top:{(p1y / 220.0) * 100.0:.2}%;",
                        onmousedown: move |evt| {
                            evt.stop_propagation();
                            evt.prevent_default();
                            active_pt.set(ActivePoint::P1);
                            spawn(async move {
                                if let Some(el) = svg_el() {
                                    if let Ok(r) = el.get_client_rect().await {
                                        svg_bounds.set(Some((r.origin.x, r.origin.y, r.size.width, r.size.height)));
                                    }
                                }
                            });
                        },
                        ontouchstart: move |evt| {
                            evt.stop_propagation();
                            evt.prevent_default();
                            active_pt.set(ActivePoint::P1);
                            spawn(async move {
                                if let Some(el) = svg_el() {
                                    if let Ok(r) = el.get_client_rect().await {
                                        svg_bounds.set(Some((r.origin.x, r.origin.y, r.size.width, r.size.height)));
                                    }
                                }
                            });
                        },
                    }
                    button {
                        r#type: "button",
                        aria_label: "Control point P2",
                        class: "cw-bezier-handle",
                        style: "left:{(p2x / 220.0) * 100.0:.2}%;top:{(p2y / 220.0) * 100.0:.2}%;",
                        onmousedown: move |evt| {
                            evt.stop_propagation();
                            evt.prevent_default();
                            active_pt.set(ActivePoint::P2);
                            spawn(async move {
                                if let Some(el) = svg_el() {
                                    if let Ok(r) = el.get_client_rect().await {
                                        svg_bounds.set(Some((r.origin.x, r.origin.y, r.size.width, r.size.height)));
                                    }
                                }
                            });
                        },
                        ontouchstart: move |evt| {
                            evt.stop_propagation();
                            evt.prevent_default();
                            active_pt.set(ActivePoint::P2);
                            spawn(async move {
                                if let Some(el) = svg_el() {
                                    if let Ok(r) = el.get_client_rect().await {
                                        svg_bounds.set(Some((r.origin.x, r.origin.y, r.size.width, r.size.height)));
                                    }
                                }
                            });
                        },
                    }
                }

                div {
                    class: "cw-stack-sm cw-flex-1",
                    style: "min-width:200px;",
                    div {
                        class: "cw-mono cw-text-xs",
                        style: "padding:6px 10px;border-radius:10px;background:var(--cw-bg-input);border:1px solid var(--cw-border);",
                        "{css_fn}"
                    }

                    if show_presets {
                        div {
                            class: "cw-row-wrap",
                            style: "gap:6px;",
                            for p in BEZIER_PRESETS.iter() {
                                {
                                    let preset_curve = p.curve;
                                    rsx! {
                                        Button {
                                            key: "{p.id}",
                                            size: ControlSize::Sm,
                                            variant: if (c.x1 - preset_curve.x1).abs() < 0.02
                                                && (c.y1 - preset_curve.y1).abs() < 0.02
                                                && (c.x2 - preset_curve.x2).abs() < 0.02
                                                && (c.y2 - preset_curve.y2).abs() < 0.02
                                            {
                                                ButtonVariant::Accent
                                            } else {
                                                ButtonVariant::Standard
                                            },
                                            onclick: move |_| {
                                                live_curve.set(preset_curve);
                                                if let Some(cb) = &on_change {
                                                    cb.call(preset_curve);
                                                }
                                            },
                                            "{p.label}"
                                        }
                                    }
                                }
                            }
                        }
                    }

                    if show_preview {
                        div {
                            class: "cw-stack-xs",
                            div {
                                class: "cw-row-between",
                                span { class: "cw-label-caps", "Motion Preview" }
                                Button {
                                    size: ControlSize::Sm,
                                    variant: ButtonVariant::Subtle,
                                    left_icon: Some(IconName::Play),
                                    onclick: move |_| preview_end.set(!preview_end()),
                                    "Animate"
                                }
                            }
                            div {
                                class: "cw-bezier-preview-track",
                                span {
                                    class: "cw-bezier-preview-dot",
                                    style: "left:{dot_left};transition:left 0.9s {css_fn};",
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
