use std::rc::Rc;

use dioxus::prelude::*;

use super::button::{Button, ButtonVariant, ControlSize};
use super::color_studio::ColorSwatchPopover;
pub use super::gradient_model::{GradientKind, GradientSpec, GradientStop};
use crate::icons::IconName;
use crate::theme::normalize_hex_with_fallback;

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
                style: "position:fixed;inset:0;z-index:9999;cursor:var(--cw-cursor-grabbing);user-select:none;touch-action:none;",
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
                style: "touch-action:none;",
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
                ontouchstart: move |evt| {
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
                ontouchmove: move |evt| {
                    if let (Some((cx, cy)), Some(t)) = (drag_center(), evt.data().touches().first()) {
                        evt.prevent_default();
                        let p = t.client_coordinates();
                        let deg = ((p.y - cy).atan2(p.x - cx).to_degrees() + 90.0).rem_euclid(360.0).round();
                        if let Some(cb) = &on_change {
                            cb.call(deg);
                        }
                    }
                },
                ontouchend: move |_| drag_center.set(None),
                ontouchcancel: move |_| drag_center.set(None),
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
                style: "position:fixed;inset:0;z-index:9999;cursor:var(--cw-cursor-grabbing);user-select:none;touch-action:none;",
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
                style: "touch-action:none;",
                ontouchmove: move |evt| {
                    if let (Some(d), Some(t)) = (stop_drag(), evt.data().touches().first()) {
                        evt.prevent_default();
                        let c = t.client_coordinates();
                        let mut next = live.read().clone();
                        let pct = (((c.x - d.bar_ox) / d.bar_w.max(1.0)) * 100.0).clamp(0.0, 100.0);
                        let rounded = (pct * 10.0).round() / 10.0;
                        if let Some(st) = next.stops.iter_mut().find(|s| s.id == d.stop_id) {
                            st.offset_pct = rounded;
                        }
                        emit(live, next);
                    }
                },
                ontouchend: move |_| stop_drag.set(None),
                ontouchcancel: move |_| stop_drag.set(None),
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
                        let sid_touch = st.id.clone();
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
                                style: "left:{st_pct:.1}%;background:{st_hex};touch-action:none;",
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
                                ontouchstart: move |evt| {
                                    evt.stop_propagation();
                                    evt.prevent_default();
                                    selected_stop.set(sid_touch.clone());
                                    let drag_id = sid_touch.clone();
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
                                ColorSwatchPopover {
                                    value_hex: st.hex.clone(),
                                    size_px: 28,
                                    label: "Selected stop color".to_string(),
                                    on_change: move |hex: String| {
                                        let mut next = live.read().clone();
                                        if let Some(item) = next.stops.iter_mut().find(|x| x.id == edit_id_hex) {
                                            item.hex = normalize_hex_with_fallback(&hex, "#38bdf8");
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
