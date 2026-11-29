use std::rc::Rc;

use dioxus::prelude::*;

/// Computes a 270° clockwise SVG arc path starting at `-225°` (`7:30` clock position)
/// and sweeping up to `fraction * 270°`.
pub fn compute_rotary_arc_path(fraction: f64, cx: f64, cy: f64, radius: f64) -> String {
    let f = fraction.clamp(0.0, 1.0);
    if f <= 0.002 {
        return String::new();
    }
    let start_rad = (-225.0_f64).to_radians();
    let sweep_deg = f * 270.0;
    let end_rad = (-225.0 + sweep_deg).to_radians();
    let (sx, sy) = (cx + radius * start_rad.cos(), cy + radius * start_rad.sin());
    let (ex, ey) = (cx + radius * end_rad.cos(), cy + radius * end_rad.sin());
    let large = if sweep_deg > 180.0 { 1 } else { 0 };
    format!("M {sx:.2} {sy:.2} A {radius:.2} {radius:.2} 0 {large} 1 {ex:.2} {ey:.2}")
}

#[component]
pub fn RotaryKnob(
    label: String,
    value: f64,
    #[props(default = 0.0)] min: f64,
    #[props(default = 100.0)] max: f64,
    #[props(default)] default_value: Option<f64>,
    #[props(default = String::new())] unit: String,
    #[props(default = 68)] size_px: u16,
    #[props(default)] on_change: Option<EventHandler<f64>>,
) -> Element {
    let safe_max = if max > min { max } else { min + 100.0 };
    let span = (safe_max - min).max(1e-6);
    let reset_val = default_value.unwrap_or(value).clamp(min, safe_max);

    let mut prev_prop = use_signal(|| value);
    let mut live_val = use_signal(|| value.clamp(min, safe_max));
    let mut drag_start: Signal<Option<(f64, f64)>> = use_signal(|| None);

    if (*prev_prop.peek() - value).abs() > 1e-4 {
        prev_prop.set(value);
        live_val.set(value.clamp(min, safe_max));
    }

    let emit = move |mut sig: Signal<f64>, next: f64| {
        let clamped = ((next.clamp(min, safe_max)) * 10.0).round() / 10.0;
        sig.set(clamped);
        if let Some(cb) = &on_change {
            cb.call(clamped);
        }
    };

    let cur = live_val();
    let frac = ((cur - min) / span).clamp(0.0, 1.0);
    let bg_arc = compute_rotary_arc_path(1.0, 36.0, 36.0, 27.0);
    let fg_arc = compute_rotary_arc_path(frac, 36.0, 36.0, 27.0);
    let pointer_deg = -135.0 + frac * 270.0;

    rsx! {
        if drag_start().is_some() {
            div {
                style: "position:fixed;inset:0;z-index:9999;cursor:ns-resize;user-select:none;touch-action:none;",
                onmousemove: move |evt| {
                    if evt.data().held_buttons().is_empty() {
                        drag_start.set(None);
                        return;
                    }
                    if let Some((sy, orig)) = drag_start() {
                        let cy = evt.data().client_coordinates().y;
                        let sens = if evt.modifiers().shift() { 0.0018 } else { 0.0065 };
                        let delta = (sy - cy) * sens * span;
                        emit(live_val, orig + delta);
                    }
                },
                onmouseup: move |_| drag_start.set(None),
            }
        }

        div {
            class: "cw-knob-wrap",
            div {
                role: "slider",
                tabindex: "0",
                aria_label: "{label}",
                aria_valuemin: "{min}",
                aria_valuemax: "{safe_max}",
                aria_valuenow: "{cur:.1}",
                title: "Drag vertically to adjust (Shift = fine, Double-click = reset)",
                class: "cw-knob-dial",
                style: "width:{size_px}px;height:{size_px}px;touch-action:none;",
                onmousedown: move |evt| {
                    evt.prevent_default();
                    let cy = evt.data().client_coordinates().y;
                    drag_start.set(Some((cy, live_val())));
                },
                ontouchstart: move |evt| {
                    if let Some(t) = evt.data().touches().first() {
                        evt.prevent_default();
                        drag_start.set(Some((t.client_coordinates().y, live_val())));
                    }
                },
                ontouchmove: move |evt| {
                    if let (Some((sy, orig)), Some(t)) = (drag_start(), evt.data().touches().first()) {
                        evt.prevent_default();
                        let delta = (sy - t.client_coordinates().y) * 0.0065 * span;
                        emit(live_val, orig + delta);
                    }
                },
                ontouchend: move |_| drag_start.set(None),
                ontouchcancel: move |_| drag_start.set(None),
                ondoubleclick: move |_| emit(live_val, reset_val),
                onkeydown: move |evt| {
                    let step = span * if evt.modifiers().shift() { 0.1 } else { 0.02 };
                    match evt.key() {
                        Key::ArrowUp | Key::ArrowRight => {
                            evt.prevent_default();
                            emit(live_val, live_val() + step);
                        }
                        Key::ArrowDown | Key::ArrowLeft => {
                            evt.prevent_default();
                            emit(live_val, live_val() - step);
                        }
                        _ => {}
                    }
                },

                svg {
                    "aria-label": "Rotary dial arc",
                    view_box: "0 0 72 72",
                    class: "cw-knob-svg",
                    path {
                        d: "{bg_arc}",
                        fill: "none",
                        stroke: "var(--cw-border-strong)",
                        stroke_width: "4.5",
                        stroke_linecap: "round",
                    }
                    if !fg_arc.is_empty() {
                        path {
                            d: "{fg_arc}",
                            fill: "none",
                            stroke: "var(--cw-accent-primary)",
                            stroke_width: "4.5",
                            stroke_linecap: "round",
                        }
                    }
                }

                div {
                    class: "cw-knob-cap",
                    span {
                        class: "cw-knob-tick",
                        style: "transform:rotate({pointer_deg:.1}deg);",
                    }
                }
            }
            span { class: "cw-mono cw-text-xs cw-text-accent cw-tabular", style: "font-weight:700;", "{cur:.1}{unit}" }
            span { class: "cw-text-xs cw-text-muted", style: "font-weight:600;", "{label}" }
        }
    }
}

#[component]
pub fn XyVectorPad(
    label: String,
    #[props(default = (0.0, 0.0))] value: (f64, f64),
    #[props(default = (-100.0, 100.0))] x_range: (f64, f64),
    #[props(default = (-100.0, 100.0))] y_range: (f64, f64),
    #[props(default = 148)] size_px: u16,
    #[props(default)] on_change: Option<EventHandler<(f64, f64)>>,
) -> Element {
    let x_span = (x_range.1 - x_range.0).abs().max(1e-6);
    let y_span = (y_range.1 - y_range.0).abs().max(1e-6);
    let reset_pt = (
        0.0_f64.clamp(x_range.0, x_range.1),
        0.0_f64.clamp(y_range.0, y_range.1),
    );

    let mut prev_prop = use_signal(|| value);
    let mut live_pt = use_signal(|| {
        (
            value.0.clamp(x_range.0, x_range.1),
            value.1.clamp(y_range.0, y_range.1),
        )
    });
    let mut pad_el: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let mut drag_rect: Signal<Option<(f64, f64, f64, f64)>> = use_signal(|| None);

    if *prev_prop.peek() != value {
        prev_prop.set(value);
        live_pt.set((
            value.0.clamp(x_range.0, x_range.1),
            value.1.clamp(y_range.0, y_range.1),
        ));
    }

    let emit = move |mut sig: Signal<(f64, f64)>, nx: f64, ny: f64| {
        let rx = ((nx.clamp(x_range.0, x_range.1)) * 10.0).round() / 10.0;
        let ry = ((ny.clamp(y_range.0, y_range.1)) * 10.0).round() / 10.0;
        sig.set((rx, ry));
        if let Some(cb) = &on_change {
            cb.call((rx, ry));
        }
    };

    let (vx, vy) = live_pt();
    let px_pct = (((vx - x_range.0) / x_span) * 100.0).clamp(0.0, 100.0);
    let py_pct = ((1.0 - (vy - y_range.0) / y_span) * 100.0).clamp(0.0, 100.0);
    let ox_pct = (((reset_pt.0 - x_range.0) / x_span) * 100.0).clamp(0.0, 100.0);
    let oy_pct = ((1.0 - (reset_pt.1 - y_range.0) / y_span) * 100.0).clamp(0.0, 100.0);

    rsx! {
        if drag_rect().is_some() {
            div {
                style: "position:fixed;inset:0;z-index:9999;cursor:crosshair;user-select:none;touch-action:none;",
                onmousemove: move |evt| {
                    if evt.data().held_buttons().is_empty() {
                        drag_rect.set(None);
                        return;
                    }
                    if let Some((ox, oy, w, h)) = drag_rect() {
                        let c = evt.data().client_coordinates();
                        let tx = ((c.x - ox) / w.max(1.0)).clamp(0.0, 1.0);
                        let ty = (1.0 - (c.y - oy) / h.max(1.0)).clamp(0.0, 1.0);
                        emit(live_pt, x_range.0 + tx * x_span, y_range.0 + ty * y_span);
                    }
                },
                onmouseup: move |_| drag_rect.set(None),
            }
        }

        div {
            class: "cw-stack-xs",
            style: "align-items:center;",
            div {
                aria_label: "{label}",
                title: "Drag to set 2D vector (Double-click to reset origin)",
                class: "cw-xypad",
                style: "width:{size_px}px;height:{size_px}px;touch-action:none;",
                onmounted: move |evt| pad_el.set(Some(evt.data())),
                onmousedown: move |evt| {
                    evt.prevent_default();
                    let c = evt.data().client_coordinates();
                    spawn(async move {
                        if let Some(el) = pad_el() {
                            if let Ok(r) = el.get_client_rect().await {
                                let w = r.size.width.max(1.0);
                                let h = r.size.height.max(1.0);
                                let tx = ((c.x - r.origin.x) / w).clamp(0.0, 1.0);
                                let ty = (1.0 - (c.y - r.origin.y) / h).clamp(0.0, 1.0);
                                emit(live_pt, x_range.0 + tx * x_span, y_range.0 + ty * y_span);
                                drag_rect.set(Some((r.origin.x, r.origin.y, w, h)));
                            }
                        }
                    });
                },
                ontouchstart: move |evt| {
                    if let Some(t) = evt.data().touches().first() {
                        evt.prevent_default();
                        let c = t.client_coordinates();
                        spawn(async move {
                            if let Some(el) = pad_el() {
                                if let Ok(r) = el.get_client_rect().await {
                                    let w = r.size.width.max(1.0);
                                    let h = r.size.height.max(1.0);
                                    let tx = ((c.x - r.origin.x) / w).clamp(0.0, 1.0);
                                    let ty = (1.0 - (c.y - r.origin.y) / h).clamp(0.0, 1.0);
                                    emit(live_pt, x_range.0 + tx * x_span, y_range.0 + ty * y_span);
                                    drag_rect.set(Some((r.origin.x, r.origin.y, w, h)));
                                }
                            }
                        });
                    }
                },
                ontouchmove: move |evt| {
                    if let (Some((ox, oy, w, h)), Some(t)) = (drag_rect(), evt.data().touches().first()) {
                        evt.prevent_default();
                        let c = t.client_coordinates();
                        let tx = ((c.x - ox) / w.max(1.0)).clamp(0.0, 1.0);
                        let ty = (1.0 - (c.y - oy) / h.max(1.0)).clamp(0.0, 1.0);
                        emit(live_pt, x_range.0 + tx * x_span, y_range.0 + ty * y_span);
                    }
                },
                ontouchend: move |_| drag_rect.set(None),
                ontouchcancel: move |_| drag_rect.set(None),
                ondoubleclick: move |_| emit(live_pt, reset_pt.0, reset_pt.1),

                svg {
                    "aria-label": "2D vector tether",
                    view_box: "0 0 100 100",
                    class: "cw-xypad-svg",
                    line { x1: "{ox_pct:.1}", y1: "0", x2: "{ox_pct:.1}", y2: "100", stroke: "var(--cw-border)", stroke_dasharray: "3 3", stroke_width: "1" }
                    line { x1: "0", y1: "{oy_pct:.1}", x2: "100", y2: "{oy_pct:.1}", stroke: "var(--cw-border)", stroke_dasharray: "3 3", stroke_width: "1" }
                    line {
                        x1: "{ox_pct:.1}",
                        y1: "{oy_pct:.1}",
                        x2: "{px_pct:.1}",
                        y2: "{py_pct:.1}",
                        stroke: "var(--cw-accent-primary)",
                        stroke_width: "2",
                        stroke_linecap: "round",
                    }
                }

                span {
                    class: "cw-xypad-reticle",
                    style: "left:{px_pct:.1}%;top:{py_pct:.1}%;",
                }
            }
            div {
                class: "cw-row",
                style: "gap:6px;",
                span { class: "cw-text-xs cw-text-muted", style: "font-weight:600;", "{label}" }
                span { class: "cw-mono cw-text-xs cw-text-accent cw-tabular", "({vx:.0}, {vy:.0})" }
            }
        }
    }
}
