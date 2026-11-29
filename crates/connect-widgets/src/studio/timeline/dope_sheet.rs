use std::rc::Rc;

use dioxus::prelude::*;

use super::keyframes::KeyframeEasing;
use crate::icons::{Icon, IconName};
use crate::inputs::{Button, ButtonVariant, ControlSize};

#[derive(Clone, PartialEq, Debug)]
pub struct CurveKeyframe {
    pub id: String,
    pub time: f64,
    pub value: f64,
    pub easing: KeyframeEasing,
}

impl CurveKeyframe {
    pub fn new(id: impl Into<String>, time: f64, value: f64) -> Self {
        Self {
            id: id.into(),
            time: time.max(0.0),
            value,
            easing: KeyframeEasing::Ease,
        }
    }

    pub fn with_easing(mut self, easing: KeyframeEasing) -> Self {
        self.easing = easing;
        self
    }
}

pub fn sort_curve_keyframes(keyframes: &[CurveKeyframe]) -> Vec<CurveKeyframe> {
    let mut sorted = keyframes.to_vec();
    sorted.sort_by(|a, b| a.time.total_cmp(&b.time).then_with(|| a.id.cmp(&b.id)));
    sorted
}

/// Evaluates the interpolated curve value at `time` across sorted keyframes.
pub fn evaluate_keyframe_curve(keyframes: &[CurveKeyframe], time: f64) -> f64 {
    let sorted = sort_curve_keyframes(keyframes);
    if sorted.is_empty() {
        return 0.0;
    }
    if time <= sorted[0].time {
        return sorted[0].value;
    }
    let last = &sorted[sorted.len() - 1];
    if time >= last.time {
        return last.value;
    }
    for pair in sorted.windows(2) {
        let a = &pair[0];
        let b = &pair[1];
        if time >= a.time && time <= b.time {
            let span = (b.time - a.time).max(1e-6);
            let t = ((time - a.time) / span).clamp(0.0, 1.0);
            return match a.easing {
                KeyframeEasing::Hold => a.value,
                KeyframeEasing::Linear => a.value + (b.value - a.value) * t,
                KeyframeEasing::Ease => {
                    let s = t * t * (3.0 - 2.0 * t);
                    a.value + (b.value - a.value) * s
                }
            };
        }
    }
    last.value
}

fn map_pt(
    time: f64,
    val: f64,
    dur: f64,
    min_v: f64,
    max_v: f64,
    w: f64,
    h: f64,
    pad: f64,
) -> (f64, f64) {
    let tx = (time / dur.max(0.1)).clamp(0.0, 1.0);
    let span_v = (max_v - min_v).abs().max(1e-6);
    let ty = ((val - min_v) / span_v).clamp(0.0, 1.0);
    let x = pad + tx * (w - pad * 2.0).max(1.0);
    let y = (h - pad) - ty * (h - pad * 2.0).max(1.0);
    (x, y)
}

/// Builds `(stroke_path, area_path)` SVG geometry for a time-vs-value keyframe curve.
pub fn build_keyframe_curve_svg_path(
    keyframes: &[CurveKeyframe],
    duration: f64,
    val_bounds: (f64, f64),
    plot_size: (f64, f64),
) -> (String, String) {
    let sorted = sort_curve_keyframes(keyframes);
    if sorted.is_empty() {
        return (String::new(), String::new());
    }
    let (w, h) = (plot_size.0.max(80.0), plot_size.1.max(60.0));
    let pad = 12.0;
    let (min_v, max_v) = val_bounds;

    let (fx, fy) = map_pt(sorted[0].time, sorted[0].value, duration, min_v, max_v, w, h, pad);
    let mut stroke = format!("M {fx:.2} {fy:.2}");

    for pair in sorted.windows(2) {
        let a = &pair[0];
        let b = &pair[1];
        let (ax, ay) = map_pt(a.time, a.value, duration, min_v, max_v, w, h, pad);
        let (bx, by) = map_pt(b.time, b.value, duration, min_v, max_v, w, h, pad);
        match a.easing {
            KeyframeEasing::Linear => {
                stroke.push_str(&format!(" L {bx:.2} {by:.2}"));
            }
            KeyframeEasing::Hold => {
                stroke.push_str(&format!(" L {bx:.2} {ay:.2} L {bx:.2} {by:.2}"));
            }
            KeyframeEasing::Ease => {
                let cx1 = ax + (bx - ax) * 0.44;
                let cx2 = bx - (bx - ax) * 0.44;
                stroke.push_str(&format!(" C {cx1:.2} {ay:.2}, {cx2:.2} {by:.2}, {bx:.2} {by:.2}"));
            }
        }
    }

    let last = &sorted[sorted.len() - 1];
    let (lx, _) = map_pt(last.time, last.value, duration, min_v, max_v, w, h, pad);
    let bottom = h - pad;
    let area = format!("{stroke} L {lx:.2} {bottom:.2} L {fx:.2} {bottom:.2} Z");
    (stroke, area)
}

#[derive(Clone)]
enum CurveDrag {
    Idle,
    Keyframe {
        id: String,
        ox: f64,
        oy: f64,
        w: f64,
        h: f64,
    },
    Scrub {
        ox: f64,
        w: f64,
    },
}

#[component]
pub fn KeyframeCurveEditor(
    #[props(default = "Property Value Curve".to_string())] label: String,
    #[props(default = String::new())] unit: String,
    #[props(default = 8.0)] duration_secs: f64,
    #[props(default = (0.0, 100.0))] value_range: (f64, f64),
    #[props(default = 2.4)] playhead_time: f64,
    keyframes: Vec<CurveKeyframe>,
    #[props(default)] on_change: Option<EventHandler<Vec<CurveKeyframe>>>,
    #[props(default)] on_scrub_playhead: Option<EventHandler<f64>>,
) -> Element {
    let safe_dur = duration_secs.max(0.5);
    let (min_v, max_v) = if value_range.1 > value_range.0 {
        value_range
    } else {
        (value_range.0, value_range.0 + 100.0)
    };

    let mut prev_kf = use_signal(|| keyframes.clone());
    let mut live_kf = use_signal(|| sort_curve_keyframes(&keyframes));
    let mut prev_ph = use_signal(|| playhead_time);
    let mut live_ph = use_signal(|| playhead_time.clamp(0.0, safe_dur));
    let mut selected_id = use_signal(|| keyframes.first().map(|k| k.id.clone()).unwrap_or_default());
    let mut seq = use_signal(|| 20_u32);
    let mut plot_el: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let mut drag = use_signal(|| CurveDrag::Idle);

    if *prev_kf.peek() != keyframes {
        prev_kf.set(keyframes.clone());
        live_kf.set(sort_curve_keyframes(&keyframes));
    }
    if (*prev_ph.peek() - playhead_time).abs() > 1e-3 {
        prev_ph.set(playhead_time);
        live_ph.set(playhead_time.clamp(0.0, safe_dur));
    }

    let svg_w = 560.0_f64;
    let svg_h = 168.0_f64;
    let pad = 12.0_f64;

    let sorted = live_kf.read().clone();
    let ph = live_ph();
    let cur_val = evaluate_keyframe_curve(&sorted, ph);
    let (stroke_d, area_d) = build_keyframe_curve_svg_path(&sorted, safe_dur, (min_v, max_v), (svg_w, svg_h));
    let (ph_x, ph_y) = map_pt(ph, cur_val, safe_dur, min_v, max_v, svg_w, svg_h, pad);
    let ph_pct = ((ph_x / svg_w) * 100.0).clamp(0.0, 100.0);
    let ph_y_pct = ((ph_y / svg_h) * 100.0).clamp(0.0, 100.0);

    let sel_id = selected_id();
    let sel_kf = sorted.iter().find(|k| k.id == sel_id).cloned();
    let can_delete = sorted.len() > 2;
    let is_dragging = !matches!(drag(), CurveDrag::Idle);

    let emit_kf = move |mut sig: Signal<Vec<CurveKeyframe>>, next: Vec<CurveKeyframe>| {
        let ordered = sort_curve_keyframes(&next);
        sig.set(ordered.clone());
        if let Some(cb) = &on_change {
            cb.call(ordered);
        }
    };

    rsx! {
        if is_dragging {
            div {
                style: "position:fixed;inset:0;z-index:9999;cursor:var(--cw-cursor-grabbing);user-select:none;touch-action:none;",
                onmousemove: move |evt| {
                    if evt.data().held_buttons().is_empty() {
                        drag.set(CurveDrag::Idle);
                        return;
                    }
                    let c = evt.data().client_coordinates();
                    match drag() {
                        CurveDrag::Idle => {}
                        CurveDrag::Keyframe { id, ox, oy, w, h } => {
                            let tx = ((c.x - ox) / w.max(1.0)).clamp(0.0, 1.0);
                            let ty = (1.0 - (c.y - oy) / h.max(1.0)).clamp(0.0, 1.0);
                            let next_t = ((tx * safe_dur) * 20.0).round() / 20.0;
                            let next_v = ((min_v + ty * (max_v - min_v)) * 10.0).round() / 10.0;
                            let mut list = live_kf.read().clone();
                            if let Some(item) = list.iter_mut().find(|k| k.id == id) {
                                item.time = next_t;
                                item.value = next_v;
                            }
                            emit_kf(live_kf, list);
                        }
                        CurveDrag::Scrub { ox, w } => {
                            let tx = ((c.x - ox) / w.max(1.0)).clamp(0.0, 1.0);
                            let next_t = tx * safe_dur;
                            live_ph.set(next_t);
                            if let Some(cb) = &on_scrub_playhead {
                                cb.call(next_t);
                            }
                        }
                    }
                },
                onmouseup: move |_| drag.set(CurveDrag::Idle),
            }
        }

        div {
            class: "cw-curve-card",
            div {
                class: "cw-row-between",
                div {
                    class: "cw-row-wrap",
                    style: "gap:8px;",
                    span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "{label}" }
                    span {
                        class: "cw-chart-tooltip cw-mono",
                        "t={ph:.2}s · {cur_val:.1}{unit}"
                    }
                }
                div {
                    class: "cw-row-wrap",
                    style: "gap:6px;",
                    if let Some(sk) = &sel_kf {
                        for mode in [KeyframeEasing::Linear, KeyframeEasing::Ease, KeyframeEasing::Hold] {
                            {
                                let kid = sk.id.clone();
                                rsx! {
                                    Button {
                                        key: "{mode.as_str()}",
                                        size: ControlSize::Sm,
                                        variant: if sk.easing == mode {
                                            ButtonVariant::Accent
                                        } else {
                                            ButtonVariant::Standard
                                        },
                                        onclick: move |_| {
                                            let mut list = live_kf.read().clone();
                                            if let Some(it) = list.iter_mut().find(|x| x.id == kid) {
                                                it.easing = mode;
                                            }
                                            emit_kf(live_kf, list);
                                        },
                                        "{mode.as_str()}"
                                    }
                                }
                            }
                        }
                    }
                    if can_delete && sel_kf.is_some() {
                        Button {
                            size: ControlSize::Sm,
                            variant: ButtonVariant::Subtle,
                            left_icon: Some(IconName::Trash),
                            onclick: move |_| {
                                let target = selected_id();
                                let mut list = live_kf.read().clone();
                                if list.len() > 2 {
                                    list.retain(|k| k.id != target);
                                    if let Some(first) = list.first() {
                                        selected_id.set(first.id.clone());
                                    }
                                    emit_kf(live_kf, list);
                                }
                            },
                            "Delete"
                        }
                    }
                }
            }

            div {
                aria_label: "Keyframe value curve graph",
                title: "Drag diamonds to edit time/value, drag empty plot to scrub playhead, or double-click to add keyframe",
                class: "cw-curve-plot",
                onmounted: move |evt| plot_el.set(Some(evt.data())),
                onmousedown: move |evt| {
                    evt.prevent_default();
                    let cx = evt.data().client_coordinates().x;
                    spawn(async move {
                        if let Some(el) = plot_el() {
                            if let Ok(r) = el.get_client_rect().await {
                                let w = r.size.width.max(1.0);
                                let next_t = (((cx - r.origin.x) / w).clamp(0.0, 1.0)) * safe_dur;
                                live_ph.set(next_t);
                                if let Some(cb) = &on_scrub_playhead {
                                    cb.call(next_t);
                                }
                                drag.set(CurveDrag::Scrub { ox: r.origin.x, w });
                            }
                        }
                    });
                },
                ontouchstart: move |evt| {
                    if let Some(t) = evt.data().touches().first() {
                        evt.prevent_default();
                        let cx = t.client_coordinates().x;
                        spawn(async move {
                            if let Some(el) = plot_el() {
                                if let Ok(r) = el.get_client_rect().await {
                                    let w = r.size.width.max(1.0);
                                    let next_t = (((cx - r.origin.x) / w).clamp(0.0, 1.0)) * safe_dur;
                                    live_ph.set(next_t);
                                    if let Some(cb) = &on_scrub_playhead {
                                        cb.call(next_t);
                                    }
                                    drag.set(CurveDrag::Scrub { ox: r.origin.x, w });
                                }
                            }
                        });
                    }
                },
                ontouchmove: move |evt| {
                    if !matches!(drag(), CurveDrag::Idle) {
                        if let Some(t) = evt.data().touches().first() {
                            evt.prevent_default();
                            let c = t.client_coordinates();
                            match drag() {
                                CurveDrag::Idle => {}
                                CurveDrag::Keyframe { id, ox, oy, w, h } => {
                                    let tx = ((c.x - ox) / w.max(1.0)).clamp(0.0, 1.0);
                                    let ty = (1.0 - (c.y - oy) / h.max(1.0)).clamp(0.0, 1.0);
                                    let next_t = ((tx * safe_dur) * 20.0).round() / 20.0;
                                    let next_v = ((min_v + ty * (max_v - min_v)) * 10.0).round() / 10.0;
                                    let mut list = live_kf.read().clone();
                                    if let Some(item) = list.iter_mut().find(|k| k.id == id) {
                                        item.time = next_t;
                                        item.value = next_v;
                                    }
                                    emit_kf(live_kf, list);
                                }
                                CurveDrag::Scrub { ox, w } => {
                                    let tx = ((c.x - ox) / w.max(1.0)).clamp(0.0, 1.0);
                                    let next_t = tx * safe_dur;
                                    live_ph.set(next_t);
                                    if let Some(cb) = &on_scrub_playhead {
                                        cb.call(next_t);
                                    }
                                }
                            }
                        }
                    }
                },
                ontouchend: move |_| drag.set(CurveDrag::Idle),
                ontouchcancel: move |_| drag.set(CurveDrag::Idle),
                ondoubleclick: move |evt| {
                    let c = evt.data().client_coordinates();
                    spawn(async move {
                        if let Some(el) = plot_el() {
                            if let Ok(r) = el.get_client_rect().await {
                                let tx = ((c.x - r.origin.x) / r.size.width.max(1.0)).clamp(0.0, 1.0);
                                let ty = (1.0 - (c.y - r.origin.y) / r.size.height.max(1.0)).clamp(0.0, 1.0);
                                let new_t = ((tx * safe_dur) * 20.0).round() / 20.0;
                                let new_v = ((min_v + ty * (max_v - min_v)) * 10.0).round() / 10.0;
                                let n = seq() + 1;
                                seq.set(n);
                                let nid = format!("ckf-{n}");
                                let mut list = live_kf.read().clone();
                                list.push(CurveKeyframe::new(nid.clone(), new_t, new_v));
                                selected_id.set(nid);
                                emit_kf(live_kf, list);
                            }
                        }
                    });
                },

                svg {
                    "aria-label": "Interpolated keyframe curve",
                    view_box: "0 0 {svg_w} {svg_h}",
                    preserve_aspect_ratio: "none",
                    class: "cw-curve-svg",
                    for row in [0.25_f64, 0.5, 0.75] {
                        line {
                            key: "grid-{row}",
                            x1: "0",
                            y1: "{svg_h * row:.1}",
                            x2: "{svg_w}",
                            y2: "{svg_h * row:.1}",
                            stroke: "var(--cw-border)",
                            stroke_dasharray: "4 4",
                            stroke_width: "1",
                        }
                    }
                    if !area_d.is_empty() {
                        path {
                            d: "{area_d}",
                            fill: "rgba(var(--cw-accent-rgb), 0.16)",
                        }
                    }
                    if !stroke_d.is_empty() {
                        path {
                            d: "{stroke_d}",
                            fill: "none",
                            stroke: "var(--cw-accent-primary)",
                            stroke_width: "2.4",
                            stroke_linecap: "round",
                        }
                    }
                }

                div {
                    class: "cw-curve-playhead",
                    style: "left:{ph_pct:.2}%;",
                    span {
                        class: "cw-curve-playhead-dot",
                        style: "top:{ph_y_pct:.2}%;",
                    }
                }

                for kf in sorted.iter() {
                    {
                        let (kx, ky) = map_pt(kf.time, kf.value, safe_dur, min_v, max_v, svg_w, svg_h, pad);
                        let left_pct = ((kx / svg_w) * 100.0).clamp(0.0, 100.0);
                        let top_pct = ((ky / svg_h) * 100.0).clamp(0.0, 100.0);
                        let is_sel = kf.id == sel_id;
                        let kid = kf.id.clone();
                        let drag_id = kf.id.clone();
                        let touch_drag_id = kf.id.clone();
                        rsx! {
                            button {
                                key: "{kid}",
                                r#type: "button",
                                aria_label: "Curve keyframe {kid}",
                                title: "{kf.time:.2}s · {kf.value:.1}{unit} ({kf.easing.as_str()})",
                                "data-selected": "{is_sel}",
                                "data-easing": "{kf.easing.as_str()}",
                                class: "cw-curve-node",
                                style: "left:{left_pct:.2}%;top:{top_pct:.2}%;touch-action:none;",
                                onmousedown: move |evt| {
                                    evt.stop_propagation();
                                    evt.prevent_default();
                                    selected_id.set(drag_id.clone());
                                    let did = drag_id.clone();
                                    spawn(async move {
                                        if let Some(el) = plot_el() {
                                            if let Ok(r) = el.get_client_rect().await {
                                                drag.set(CurveDrag::Keyframe {
                                                    id: did,
                                                    ox: r.origin.x,
                                                    oy: r.origin.y,
                                                    w: r.size.width.max(1.0),
                                                    h: r.size.height.max(1.0),
                                                });
                                            }
                                        }
                                    });
                                },
                                ontouchstart: move |evt| {
                                    evt.stop_propagation();
                                    evt.prevent_default();
                                    selected_id.set(touch_drag_id.clone());
                                    let did = touch_drag_id.clone();
                                    spawn(async move {
                                        if let Some(el) = plot_el() {
                                            if let Ok(r) = el.get_client_rect().await {
                                                drag.set(CurveDrag::Keyframe {
                                                    id: did,
                                                    ox: r.origin.x,
                                                    oy: r.origin.y,
                                                    w: r.size.width.max(1.0),
                                                    h: r.size.height.max(1.0),
                                                });
                                            }
                                        }
                                    });
                                },
                                Icon { name: IconName::Diamond, size: 10 }
                            }
                        }
                    }
                }
            }
        }
    }
}
