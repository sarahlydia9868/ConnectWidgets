use std::rc::Rc;

use dioxus::prelude::*;

use super::button::{Button, ButtonVariant, ControlSize};
use crate::icons::IconName;
use crate::theme::normalize_hex_with_fallback;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum GradientKind {
    #[default]
    Linear,
    Radial,
}

impl GradientKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Linear => "linear",
            Self::Radial => "radial",
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct GradientStop {
    pub id: String,
    pub offset_pct: f64,
    pub hex: String,
}

impl GradientStop {
    pub fn new(id: impl Into<String>, offset_pct: f64, hex: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            offset_pct: offset_pct.clamp(0.0, 100.0),
            hex: normalize_hex_with_fallback(&hex.into(), "#38bdf8"),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct GradientSpec {
    pub kind: GradientKind,
    pub angle_deg: f64,
    pub stops: Vec<GradientStop>,
}

impl Default for GradientSpec {
    fn default() -> Self {
        Self {
            kind: GradientKind::Linear,
            angle_deg: 135.0,
            stops: vec![
                GradientStop::new("s1", 0.0, "#38bdf8"),
                GradientStop::new("s2", 52.0, "#6366f1"),
                GradientStop::new("s3", 100.0, "#ec4899"),
            ],
        }
    }
}

fn hex_rgb(hex: &str) -> [u8; 3] {
    let n = normalize_hex_with_fallback(hex, "#38bdf8");
    let b = &n[1..];
    [
        u8::from_str_radix(&b[0..2], 16).unwrap_or(56),
        u8::from_str_radix(&b[2..4], 16).unwrap_or(189),
        u8::from_str_radix(&b[4..6], 16).unwrap_or(248),
    ]
}

impl GradientSpec {
    pub fn sorted_stops(&self) -> Vec<GradientStop> {
        let mut s = self.stops.clone();
        s.sort_by(|a, b| {
            a.offset_pct
                .partial_cmp(&b.offset_pct)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        s
    }

    pub fn to_css_background(&self) -> String {
        let sorted = self.sorted_stops();
        if sorted.is_empty() {
            return "linear-gradient(90deg, #38bdf8 0%, #6366f1 100%)".to_string();
        }
        let stop_list: String = sorted
            .iter()
            .map(|st| format!("{} {:.1}%", st.hex, st.offset_pct))
            .collect::<Vec<_>>()
            .join(", ");
        match self.kind {
            GradientKind::Linear => {
                format!("linear-gradient({:.0}deg, {stop_list})", self.angle_deg)
            }
            GradientKind::Radial => format!("radial-gradient(circle, {stop_list})"),
        }
    }

    pub fn to_linear_bar_css(&self) -> String {
        let sorted = self.sorted_stops();
        if sorted.is_empty() {
            return "linear-gradient(90deg, #38bdf8 0%, #6366f1 100%)".to_string();
        }
        let stop_list: String = sorted
            .iter()
            .map(|st| format!("{} {:.1}%", st.hex, st.offset_pct))
            .collect::<Vec<_>>()
            .join(", ");
        format!("linear-gradient(90deg, {stop_list})")
    }

    pub fn sample_hex_at(&self, pct: f64) -> String {
        let sorted = self.sorted_stops();
        if sorted.is_empty() {
            return "#38bdf8".to_string();
        }
        let p = pct.clamp(0.0, 100.0);
        if p <= sorted[0].offset_pct {
            return sorted[0].hex.clone();
        }
        let last = &sorted[sorted.len() - 1];
        if p >= last.offset_pct {
            return last.hex.clone();
        }
        for pair in sorted.windows(2) {
            let a = &pair[0];
            let b = &pair[1];
            if p >= a.offset_pct && p <= b.offset_pct {
                let span = (b.offset_pct - a.offset_pct).max(0.001);
                let t = ((p - a.offset_pct) / span).clamp(0.0, 1.0);
                let ca = hex_rgb(&a.hex);
                let cb = hex_rgb(&b.hex);
                let mix = |u: u8, v: u8| -> u8 {
                    (f64::from(u) + (f64::from(v) - f64::from(u)) * t)
                        .round()
                        .clamp(0.0, 255.0) as u8
                };
                return format!(
                    "#{:02x}{:02x}{:02x}",
                    mix(ca[0], cb[0]),
                    mix(ca[1], cb[1]),
                    mix(ca[2], cb[2])
                );
            }
        }
        last.hex.clone()
    }
}

#[component]
pub fn AngleDial(
    angle_deg: f64,
    #[props(default)] on_change: Option<EventHandler<f64>>,
) -> Element {
    let mut dial_el: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let mut drag_center: Signal<Option<(f64, f64)>> = use_signal(|| None);
    let norm_deg = angle_deg.rem_euclid(360.0);
    let needle_rot = norm_deg - 90.0;

    rsx! {
        if drag_center().is_some() {
            div {
                style: "position:fixed;inset:0;z-index:9999;cursor:grabbing;user-select:none;touch-action:none;",
                onmousemove: move |evt| {
                    if evt.data().held_buttons().is_empty() {
                        drag_center.set(None);
                        return;
                    }
                    if let Some((cx, cy)) = drag_center() {
                        let p = evt.data().client_coordinates();
                        let mut deg = ((p.y - cy).atan2(p.x - cx).to_degrees() + 90.0).rem_euclid(360.0);
                        if evt.modifiers().shift() {
                            deg = ((deg / 15.0).round() * 15.0).rem_euclid(360.0);
                        } else {
                            deg = deg.round();
                        }
                        if let Some(cb) = &on_change {
                            cb.call(deg);
                        }
                    }
                },
                onmouseup: move |_| drag_center.set(None),
            }
        }

        div {
            class: "cw-row",
            style: "gap:8px;",
            div {
                role: "slider",
                aria_label: "Gradient angle dial",
                title: "Drag to rotate gradient angle (Shift snaps 15°)",
                class: "cw-angle-dial",
                onmounted: move |evt| dial_el.set(Some(evt.data())),
                onmousedown: move |evt| {
                    evt.prevent_default();
                    spawn(async move {
                        if let Some(el) = dial_el() {
                            if let Ok(r) = el.get_client_rect().await {
                                drag_center.set(Some((
                                    r.origin.x + r.size.width * 0.5,
                                    r.origin.y + r.size.height * 0.5,
                                )));
                            }
                        }
                    });
                },
                span {
                    class: "cw-angle-needle",
                    style: "transform:translateY(-50%) rotate({needle_rot:.1}deg);",
                }
            }
            span {
                class: "cw-mono cw-text-xs cw-text-fg",
                style: "min-width:36px;font-weight:700;",
                "{norm_deg:.0}°"
            }
        }
    }
}

#[derive(Clone)]
struct StopDrag {
    stop_id: String,
    bar_ox: f64,
    bar_oy: f64,
    bar_w: f64,
}

#[component]
pub fn GradientBarEditor(
    #[props(default)] value: GradientSpec,
    #[props(default)] on_change: Option<EventHandler<GradientSpec>>,
) -> Element {
    let mut prev_prop = use_signal(|| value.clone());
    let mut live = use_signal(|| value.clone());
    let mut selected_stop = use_signal(|| {
        value
            .stops
            .first()
            .map(|s| s.id.clone())
            .unwrap_or_default()
    });
    let mut next_seq = use_signal(|| 10_u32);
    let mut bar_el: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let mut stop_drag: Signal<Option<StopDrag>> = use_signal(|| None);

    if *prev_prop.peek() != value {
        prev_prop.set(value.clone());
        live.set(value);
    }

    let emit = move |mut l: Signal<GradientSpec>, next: GradientSpec| {
        l.set(next.clone());
        if let Some(cb) = &on_change {
            cb.call(next);
        }
    };

    let spec = live.read().clone();
    let preview_css = spec.to_css_background();
    let bar_css = spec.to_linear_bar_css();
    let active_id = selected_stop();
    let active_stop = spec.stops.iter().find(|s| s.id == active_id).cloned();
    let can_delete = spec.stops.len() > 2;

    rsx! {
        if stop_drag().is_some() {
            div {
                style: "position:fixed;inset:0;z-index:9999;cursor:grabbing;user-select:none;touch-action:none;",
                onmousemove: move |evt| {
                    if evt.data().held_buttons().is_empty() {
                        stop_drag.set(None);
                        return;
                    }
                    if let Some(d) = stop_drag() {
                        let c = evt.data().client_coordinates();
                        let mut next = live.read().clone();
                        if (c.y - d.bar_oy).abs() > 54.0 && next.stops.len() > 2 {
                            next.stops.retain(|s| s.id != d.stop_id);
                            if let Some(first) = next.stops.first() {
                                selected_stop.set(first.id.clone());
                            }
                            stop_drag.set(None);
                            emit(live, next);
                            return;
                        }
                        let pct = (((c.x - d.bar_ox) / d.bar_w.max(1.0)) * 100.0).clamp(0.0, 100.0);
                        let rounded = (pct * 10.0).round() / 10.0;
                        if let Some(st) = next.stops.iter_mut().find(|s| s.id == d.stop_id) {
                            st.offset_pct = rounded;
                        }
                        emit(live, next);
                    }
                },
                onmouseup: move |_| stop_drag.set(None),
            }
        }

        div {
            class: "cw-grad-card",
            div {
                class: "cw-row-between",
                div {
                    class: "cw-row",
                    style: "gap:6px;",
                    for (k, lbl) in [(GradientKind::Linear, "Linear"), (GradientKind::Radial, "Radial")] {
                        Button {
                            key: "{lbl}",
                            size: ControlSize::Sm,
                            variant: if spec.kind == k {
                                ButtonVariant::Accent
                            } else {
                                ButtonVariant::Standard
                            },
                            onclick: move |_| {
                                let mut next = live.read().clone();
                                next.kind = k;
                                emit(live, next);
                            },
                            "{lbl}"
                        }
                    }
                    if spec.kind == GradientKind::Linear {
                        AngleDial {
                            angle_deg: spec.angle_deg,
                            on_change: Some(EventHandler::new(move |deg| {
                                let mut next = live.read().clone();
                                next.angle_deg = deg;
                                emit(live, next);
                            })),
                        }
                    }
                }

                div {
                    class: "cw-row",
                    style: "gap:6px;",
                    Button {
                        size: ControlSize::Sm,
                        variant: ButtonVariant::Standard,
                        left_icon: Some(IconName::Plus),
                        onclick: move |_| {
                            let mut next = live.read().clone();
                            let seq = next_seq() + 1;
                            next_seq.set(seq);
                            let new_id = format!("stop-{seq}");
                            let mid_hex = next.sample_hex_at(50.0);
                            next.stops.push(GradientStop::new(new_id.clone(), 50.0, mid_hex));
                            selected_stop.set(new_id);
                            emit(live, next);
                        },
                        "Add Stop"
                    }
                    if can_delete {
                        Button {
                            size: ControlSize::Sm,
                            variant: ButtonVariant::Subtle,
                            left_icon: Some(IconName::Trash),
                            onclick: move |_| {
                                let mut next = live.read().clone();
                                if next.stops.len() > 2 {
                                    let target = selected_stop();
                                    next.stops.retain(|s| s.id != target);
                                    if let Some(first) = next.stops.first() {
                                        selected_stop.set(first.id.clone());
                                    }
                                    emit(live, next);
                                }
                            },
                            "Remove"
                        }
                    }
                }
            }

            div {
                class: "cw-grad-preview",
                style: "background:{preview_css};",
            }

            div {
                class: "cw-grad-bar-wrap",
                div {
                    aria_label: "Gradient color stop track",
                    title: "Click track to insert stop; drag stop vertically away to remove",
                    class: "cw-grad-bar",
                    style: "background:{bar_css};",
                    onmounted: move |evt| bar_el.set(Some(evt.data())),
                    onclick: move |evt| {
                        let cx = evt.data().client_coordinates().x;
                        spawn(async move {
                            if let Some(el) = bar_el() {
                                if let Ok(r) = el.get_client_rect().await {
                                    let pct = (((cx - r.origin.x) / r.size.width.max(1.0)) * 100.0)
                                        .clamp(0.0, 100.0);
                                    let rounded = (pct * 10.0).round() / 10.0;
                                    let mut next = live.read().clone();
                                    let seq = next_seq() + 1;
                                    next_seq.set(seq);
                                    let new_id = format!("stop-{seq}");
                                    let hex = next.sample_hex_at(rounded);
                                    next.stops.push(GradientStop::new(new_id.clone(), rounded, hex));
                                    selected_stop.set(new_id);
                                    emit(live, next);
                                }
                            }
                        });
                    },
                }

                for st in spec.stops.iter() {
                    {
                        let sid = st.id.clone();
                        let sid_down = st.id.clone();
                        let is_sel = st.id == active_id;
                        let st_hex = st.hex.clone();
                        let st_pct = st.offset_pct;
                        rsx! {
                            button {
                                key: "{sid}",
                                r#type: "button",
                                aria_label: "Gradient stop {sid}",
                                "data-selected": "{is_sel}",
                                class: "cw-grad-stop",
                                style: "left:{st_pct:.1}%;background:{st_hex};",
                                onmousedown: move |evt| {
                                    evt.stop_propagation();
                                    evt.prevent_default();
                                    selected_stop.set(sid_down.clone());
                                    let drag_id = sid_down.clone();
                                    spawn(async move {
                                        if let Some(el) = bar_el() {
                                            if let Ok(r) = el.get_client_rect().await {
                                                stop_drag.set(Some(StopDrag {
                                                    stop_id: drag_id,
                                                    bar_ox: r.origin.x,
                                                    bar_oy: r.origin.y,
                                                    bar_w: r.size.width.max(1.0),
                                                }));
                                            }
                                        }
                                    });
                                },
                            }
                        }
                    }
                }
            }

            if let Some(st) = active_stop {
                {
                    let edit_id_hex = st.id.clone();
                    let edit_id_pos = st.id.clone();
                    rsx! {
                        div {
                            class: "cw-row-between",
                            div {
                                class: "cw-row",
                                style: "gap:8px;",
                                span { class: "cw-label-caps", "Selected Stop" }
                                input {
                                    r#type: "color",
                                    aria_label: "Selected stop color",
                                    value: "{st.hex}",
                                    style: "width:28px;height:28px;border:none;border-radius:8px;cursor:pointer;background:transparent;",
                                    oninput: move |evt| {
                                        let mut next = live.read().clone();
                                        if let Some(item) = next.stops.iter_mut().find(|x| x.id == edit_id_hex) {
                                            item.hex = normalize_hex_with_fallback(&evt.value(), "#38bdf8");
                                        }
                                        emit(live, next);
                                    },
                                }
                                span { class: "cw-mono cw-text-xs cw-text-fg", "{st.hex.to_ascii_uppercase()}" }
                            }
                            div {
                                class: "cw-row",
                                style: "gap:6px;",
                                span { class: "cw-text-xs cw-text-muted", "Position" }
                                input {
                                    r#type: "number",
                                    min: "0",
                                    max: "100",
                                    step: "1",
                                    aria_label: "Stop offset percent",
                                    value: "{st.offset_pct:.0}",
                                    class: "cw-input-surface cw-mono cw-text-xs",
                                    style: "width:64px;height:28px;padding:0 8px;border-radius:8px;",
                                    oninput: move |evt| {
                                        if let Ok(v) = evt.value().parse::<f64>() {
                                            let mut next = live.read().clone();
                                            if let Some(item) = next.stops.iter_mut().find(|x| x.id == edit_id_pos) {
                                                item.offset_pct = v.clamp(0.0, 100.0);
                                            }
                                            emit(live, next);
                                        }
                                    },
                                }
                                span { class: "cw-mono cw-text-xs cw-text-muted", "%" }
                            }
                        }
                    }
                }
            }

            div {
                class: "cw-mono cw-text-xs cw-text-muted cw-truncate",
                title: "{preview_css}",
                "{preview_css}"
            }
        }
    }
}
