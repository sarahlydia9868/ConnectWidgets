use std::rc::Rc;

use dioxus::prelude::*;

use super::button::{Button, ButtonVariant, ControlSize};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct LevelsParams {
    pub black_in: f64,
    pub gamma: f64,
    pub white_in: f64,
}

impl Default for LevelsParams {
    fn default() -> Self {
        Self {
            black_in: 18.0,
            gamma: 1.0,
            white_in: 238.0,
        }
    }
}

/// Maps an 8-bit luminance value (`0.0..=255.0`) through `(black_in, gamma, white_in)` into `0.0..=1.0`.
pub fn map_levels_value(input_0_255: f64, params: LevelsParams) -> f64 {
    let lo = params.black_in.clamp(0.0, 245.0);
    let hi = params.white_in.clamp(lo + 5.0, 255.0);
    let g = params.gamma.clamp(0.25, 3.0);
    let norm = ((input_0_255 - lo) / (hi - lo)).clamp(0.0, 1.0);
    norm.powf(1.0 / g).clamp(0.0, 1.0)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LevelStop {
    Black,
    Gamma,
    White,
}

#[component]
pub fn LevelsHistogram(
    #[props(default = "Luminance Input Levels".to_string())] label: String,
    bins: Vec<f32>,
    #[props(default)] value: LevelsParams,
    #[props(default)] on_change: Option<EventHandler<LevelsParams>>,
) -> Element {
    let mut prev_prop = use_signal(|| value);
    let mut live = use_signal(|| value);
    let mut bar_el: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let mut drag: Signal<Option<(LevelStop, f64, f64)>> = use_signal(|| None);

    if *prev_prop.peek() != value {
        prev_prop.set(value);
        live.set(value);
    }

    let emit = move |mut sig: Signal<LevelsParams>, next: LevelsParams| {
        sig.set(next);
        if let Some(cb) = &on_change {
            cb.call(next);
        }
    };

    let p = live();
    let b_pct = ((p.black_in / 255.0) * 100.0).clamp(0.0, 96.0);
    let w_pct = ((p.white_in / 255.0) * 100.0).clamp(b_pct + 2.0, 100.0);
    let g_ratio = ((3.0 - p.gamma) / (3.0 - 0.25)).clamp(0.1, 0.9);
    let g_pct = b_pct + (w_pct - b_pct) * g_ratio;

    let svg_w = 480.0_f64;
    let svg_h = 110.0_f64;
    let n = bins.len().max(2);
    let mut hist_d = format!("M 0.00 {svg_h:.2}");
    for (i, v) in bins.iter().copied().enumerate() {
        let x = (i as f64 / (n - 1) as f64) * svg_w;
        let y = svg_h - (v.clamp(0.02, 1.0) as f64) * (svg_h - 8.0);
        hist_d.push_str(&format!(" L {x:.2} {y:.2}"));
    }
    hist_d.push_str(&format!(" L {svg_w:.2} {svg_h:.2} Z"));

    rsx! {
        if drag().is_some() {
            div {
                style: "position:fixed;inset:0;z-index:9999;cursor:ew-resize;user-select:none;touch-action:none;",
                onmousemove: move |evt| {
                    if evt.data().held_buttons().is_empty() {
                        drag.set(None);
                        return;
                    }
                    if let Some((stop, ox, w)) = drag() {
                        let cx = evt.data().client_coordinates().x;
                        let pct = ((cx - ox) / w.max(1.0)).clamp(0.0, 1.0);
                        let mut next = live();
                        match stop {
                            LevelStop::Black => {
                                next.black_in = (pct * 255.0).clamp(0.0, (next.white_in - 8.0).max(0.0)).round();
                            }
                            LevelStop::White => {
                                next.white_in = (pct * 255.0).clamp((next.black_in + 8.0).min(255.0), 255.0).round();
                            }
                            LevelStop::Gamma => {
                                let lo = next.black_in / 255.0;
                                let hi = (next.white_in / 255.0).max(lo + 0.04);
                                let rel = ((pct - lo) / (hi - lo)).clamp(0.08, 0.92);
                                next.gamma = (((3.0 - rel * 2.75) * 100.0).round() / 100.0).clamp(0.25, 3.0);
                            }
                        }
                        emit(live, next);
                    }
                },
                onmouseup: move |_| drag.set(None),
            }
        }

        div {
            class: "cw-levels-card",
            div {
                class: "cw-row-between",
                span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "{label}" }
                div {
                    class: "cw-row",
                    style: "gap:8px;",
                    span {
                        class: "cw-mono cw-text-xs cw-text-accent cw-tabular",
                        "{p.black_in:.0} · {p.gamma:.2}γ · {p.white_in:.0}"
                    }
                    Button {
                        size: ControlSize::Sm,
                        variant: ButtonVariant::Subtle,
                        onclick: move |_| emit(live, LevelsParams::default()),
                        "Reset"
                    }
                }
            }

            div {
                class: "cw-levels-plot",
                div {
                    style: "position:absolute;top:0;bottom:0;left:{b_pct:.2}%;width:{(w_pct - b_pct).max(0.0):.2}%;\
                            background:rgba(var(--cw-accent-rgb),0.13);border-left:1px dashed var(--cw-accent-primary);\
                            border-right:1px dashed var(--cw-accent-primary);pointer-events:none;",
                }
                svg {
                    "aria-label": "Luminance histogram",
                    view_box: "0 0 {svg_w} {svg_h}",
                    preserve_aspect_ratio: "none",
                    class: "cw-curve-svg",
                    path {
                        d: "{hist_d}",
                        fill: "rgba(var(--cw-accent-rgb), 0.42)",
                        stroke: "var(--cw-accent-light)",
                        stroke_width: "1.5",
                    }
                }
            }

            div {
                class: "cw-levels-ramp-wrap",
                style: "touch-action:none;",
                onmounted: move |evt| bar_el.set(Some(evt.data())),
                ontouchmove: move |evt| {
                    if let (Some((stop, ox, w)), Some(t)) = (drag(), evt.data().touches().first()) {
                        evt.prevent_default();
                        let cx = t.client_coordinates().x;
                        let pct = ((cx - ox) / w.max(1.0)).clamp(0.0, 1.0);
                        let mut next = live();
                        match stop {
                            LevelStop::Black => {
                                next.black_in = (pct * 255.0).clamp(0.0, (next.white_in - 8.0).max(0.0)).round();
                            }
                            LevelStop::White => {
                                next.white_in = (pct * 255.0).clamp((next.black_in + 8.0).min(255.0), 255.0).round();
                            }
                            LevelStop::Gamma => {
                                let lo = next.black_in / 255.0;
                                let hi = (next.white_in / 255.0).max(lo + 0.04);
                                let rel = ((pct - lo) / (hi - lo)).clamp(0.08, 0.92);
                                next.gamma = (((3.0 - rel * 2.75) * 100.0).round() / 100.0).clamp(0.25, 3.0);
                            }
                        }
                        emit(live, next);
                    }
                },
                ontouchend: move |_| drag.set(None),
                ontouchcancel: move |_| drag.set(None),
                div { class: "cw-levels-ramp" }
                for (st, pos, bg, aria) in [
                    (LevelStop::Black, b_pct, "#0f172a", "Black input point"),
                    (LevelStop::Gamma, g_pct, "#94a3b8", "Midtone gamma point"),
                    (LevelStop::White, w_pct, "#f8fafc", "White input point"),
                ] {
                    button {
                        key: "{aria}",
                        r#type: "button",
                        aria_label: "{aria}",
                        class: "cw-levels-handle",
                        style: "left:{pos:.2}%;background:{bg};touch-action:none;",
                        onmousedown: move |evt| {
                            evt.prevent_default();
                            spawn(async move {
                                if let Some(el) = bar_el() {
                                    if let Ok(r) = el.get_client_rect().await {
                                        drag.set(Some((st, r.origin.x, r.size.width.max(1.0))));
                                    }
                                }
                            });
                        },
                        ontouchstart: move |evt| {
                            evt.stop_propagation();
                            evt.prevent_default();
                            spawn(async move {
                                if let Some(el) = bar_el() {
                                    if let Ok(r) = el.get_client_rect().await {
                                        drag.set(Some((st, r.origin.x, r.size.width.max(1.0))));
                                    }
                                }
                            });
                        },
                    }
                }
            }
        }
    }
}
