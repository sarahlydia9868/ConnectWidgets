use std::rc::Rc;

use dioxus::prelude::*;

use super::model::format_timecode_tenths;

#[derive(Clone, Copy, PartialEq)]
enum WaveDrag {
    Idle,
    Scrub { ox: f64, w: f64 },
    LoopIn { ox: f64, w: f64 },
    LoopOut { ox: f64, w: f64 },
}

#[component]
pub fn AudioWaveformScrubber(
    peaks: Vec<f32>,
    #[props(default = 12.0)] duration_secs: f64,
    #[props(default = 2.4)] current_time: f64,
    #[props(default = (2.0, 8.5))] loop_range: (f64, f64),
    #[props(default)] label: Option<String>,
    #[props(default)] on_scrub: Option<EventHandler<f64>>,
    #[props(default)] on_change_loop: Option<EventHandler<(f64, f64)>>,
) -> Element {
    let safe_dur = duration_secs.max(0.5);
    let mut prev_t = use_signal(|| current_time);
    let mut live_t = use_signal(|| current_time.clamp(0.0, safe_dur));
    let mut prev_loop = use_signal(|| loop_range);
    let mut live_loop = use_signal(|| {
        let a = loop_range.0.clamp(0.0, safe_dur);
        let b = loop_range.1.clamp(a + 0.2, safe_dur);
        (a, b)
    });
    let mut wave_el: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let mut drag = use_signal(|| WaveDrag::Idle);

    if (*prev_t.peek() - current_time).abs() > 1e-4 {
        prev_t.set(current_time);
        live_t.set(current_time.clamp(0.0, safe_dur));
    }
    if *prev_loop.peek() != loop_range {
        prev_loop.set(loop_range);
        live_loop.set(loop_range);
    }

    let cur_t = live_t();
    let (in_t, out_t) = live_loop();
    let head_pct = ((cur_t / safe_dur) * 100.0).clamp(0.0, 100.0);
    let in_pct = ((in_t / safe_dur) * 100.0).clamp(0.0, 100.0);
    let out_pct = ((out_t / safe_dur) * 100.0).clamp(0.0, 100.0);
    let span_pct = (out_pct - in_pct).max(0.5);
    let is_dragging = !matches!(drag(), WaveDrag::Idle);

    let bar_count = peaks.len().max(1);
    let vb_w = 600.0;
    let vb_h = 68.0;
    let step_x = vb_w / bar_count as f64;
    let bar_w = (step_x * 0.62).clamp(1.6, 8.0);
    let header_lbl = label.unwrap_or_else(|| "Audio Track Waveform".to_string());

    rsx! {
        if is_dragging {
            div {
                style: "position:fixed;inset:0;z-index:9999;cursor:ew-resize;user-select:none;touch-action:none;",
                onmousemove: move |evt| {
                    if evt.data().held_buttons().is_empty() {
                        drag.set(WaveDrag::Idle);
                        return;
                    }
                    let cx = evt.data().client_coordinates().x;
                    match drag() {
                        WaveDrag::Idle => {}
                        WaveDrag::Scrub { ox, w } => {
                            let t = (((cx - ox) / w.max(1.0)).clamp(0.0, 1.0)) * safe_dur;
                            live_t.set(t);
                            if let Some(cb) = &on_scrub {
                                cb.call(t);
                            }
                        }
                        WaveDrag::LoopIn { ox, w } => {
                            let (_, cur_out) = live_loop();
                            let next_in = ((((cx - ox) / w.max(1.0)).clamp(0.0, 1.0)) * safe_dur)
                                .min(cur_out - 0.2)
                                .max(0.0);
                            let next = (next_in, cur_out);
                            live_loop.set(next);
                            if let Some(cb) = &on_change_loop {
                                cb.call(next);
                            }
                        }
                        WaveDrag::LoopOut { ox, w } => {
                            let (cur_in, _) = live_loop();
                            let next_out = ((((cx - ox) / w.max(1.0)).clamp(0.0, 1.0)) * safe_dur)
                                .max(cur_in + 0.2)
                                .min(safe_dur);
                            let next = (cur_in, next_out);
                            live_loop.set(next);
                            if let Some(cb) = &on_change_loop {
                                cb.call(next);
                            }
                        }
                    }
                },
                onmouseup: move |_| drag.set(WaveDrag::Idle),
            }
        }

        div {
            class: "cw-waveform-card",
            div {
                class: "cw-row-between cw-text-xs",
                span {
                    class: "cw-text-fg",
                    style: "font-weight:700;",
                    "{header_lbl}"
                }
                div {
                    class: "cw-row cw-mono cw-text-muted",
                    style: "gap:10px;",
                    span { "In {format_timecode_tenths(in_t)} · Out {format_timecode_tenths(out_t)}" }
                    span { class: "cw-text-accent", style: "font-weight:700;", "{format_timecode_tenths(cur_t)}" }
                }
            }

            div {
                aria_label: "Audio waveform scrubber",
                class: "cw-waveform-track",
                style: "touch-action:none;",
                onmounted: move |evt| wave_el.set(Some(evt.data())),
                onmousedown: move |evt| {
                    evt.prevent_default();
                    let cx = evt.data().client_coordinates().x;
                    spawn(async move {
                        if let Some(el) = wave_el() {
                            if let Ok(r) = el.get_client_rect().await {
                                let w = r.size.width.max(1.0);
                                let t = (((cx - r.origin.x) / w).clamp(0.0, 1.0)) * safe_dur;
                                live_t.set(t);
                                if let Some(cb) = &on_scrub {
                                    cb.call(t);
                                }
                                drag.set(WaveDrag::Scrub { ox: r.origin.x, w });
                            }
                        }
                    });
                },
                ontouchstart: move |evt| {
                    if let Some(t_pt) = evt.data().touches().first() {
                        evt.prevent_default();
                        let cx = t_pt.client_coordinates().x;
                        spawn(async move {
                            if let Some(el) = wave_el() {
                                if let Ok(r) = el.get_client_rect().await {
                                    let w = r.size.width.max(1.0);
                                    let t = (((cx - r.origin.x) / w).clamp(0.0, 1.0)) * safe_dur;
                                    live_t.set(t);
                                    if let Some(cb) = &on_scrub {
                                        cb.call(t);
                                    }
                                    drag.set(WaveDrag::Scrub { ox: r.origin.x, w });
                                }
                            }
                        });
                    }
                },
                ontouchmove: move |evt| {
                    if !matches!(drag(), WaveDrag::Idle) {
                        if let Some(t_pt) = evt.data().touches().first() {
                            evt.prevent_default();
                            let cx = t_pt.client_coordinates().x;
                            match drag() {
                                WaveDrag::Idle => {}
                                WaveDrag::Scrub { ox, w } => {
                                    let t = (((cx - ox) / w.max(1.0)).clamp(0.0, 1.0)) * safe_dur;
                                    live_t.set(t);
                                    if let Some(cb) = &on_scrub {
                                        cb.call(t);
                                    }
                                }
                                WaveDrag::LoopIn { ox, w } => {
                                    let (_, cur_out) = live_loop();
                                    let next_in = ((((cx - ox) / w.max(1.0)).clamp(0.0, 1.0)) * safe_dur)
                                        .min(cur_out - 0.2)
                                        .max(0.0);
                                    let next = (next_in, cur_out);
                                    live_loop.set(next);
                                    if let Some(cb) = &on_change_loop {
                                        cb.call(next);
                                    }
                                }
                                WaveDrag::LoopOut { ox, w } => {
                                    let (cur_in, _) = live_loop();
                                    let next_out = ((((cx - ox) / w.max(1.0)).clamp(0.0, 1.0)) * safe_dur)
                                        .max(cur_in + 0.2)
                                        .min(safe_dur);
                                    let next = (cur_in, next_out);
                                    live_loop.set(next);
                                    if let Some(cb) = &on_change_loop {
                                        cb.call(next);
                                    }
                                }
                            }
                        }
                    }
                },
                ontouchend: move |_| drag.set(WaveDrag::Idle),
                ontouchcancel: move |_| drag.set(WaveDrag::Idle),

                div {
                    class: "cw-waveform-loop",
                    style: "left:{in_pct:.2}%;width:{span_pct:.2}%;",
                    span {
                        aria_label: "Loop In handle",
                        class: "cw-waveform-loop-handle cw-loop-in",
                        style: "touch-action:none;",
                        onmousedown: move |evt| {
                            evt.stop_propagation();
                            evt.prevent_default();
                            spawn(async move {
                                if let Some(el) = wave_el() {
                                    if let Ok(r) = el.get_client_rect().await {
                                        drag.set(WaveDrag::LoopIn { ox: r.origin.x, w: r.size.width.max(1.0) });
                                    }
                                }
                            });
                        },
                        ontouchstart: move |evt| {
                            evt.stop_propagation();
                            evt.prevent_default();
                            spawn(async move {
                                if let Some(el) = wave_el() {
                                    if let Ok(r) = el.get_client_rect().await {
                                        drag.set(WaveDrag::LoopIn { ox: r.origin.x, w: r.size.width.max(1.0) });
                                    }
                                }
                            });
                        },
                    }
                    span {
                        aria_label: "Loop Out handle",
                        class: "cw-waveform-loop-handle cw-loop-out",
                        style: "touch-action:none;",
                        onmousedown: move |evt| {
                            evt.stop_propagation();
                            evt.prevent_default();
                            spawn(async move {
                                if let Some(el) = wave_el() {
                                    if let Ok(r) = el.get_client_rect().await {
                                        drag.set(WaveDrag::LoopOut { ox: r.origin.x, w: r.size.width.max(1.0) });
                                    }
                                }
                            });
                        },
                        ontouchstart: move |evt| {
                            evt.stop_propagation();
                            evt.prevent_default();
                            spawn(async move {
                                if let Some(el) = wave_el() {
                                    if let Ok(r) = el.get_client_rect().await {
                                        drag.set(WaveDrag::LoopOut { ox: r.origin.x, w: r.size.width.max(1.0) });
                                    }
                                }
                            });
                        },
                    }
                }

                svg {
                    view_box: "0 0 {vb_w:.0} {vb_h:.0}",
                    preserve_aspect_ratio: "none",
                    class: "cw-waveform-svg",
                    for (idx, &amp) in peaks.iter().enumerate() {
                        {
                            let clamped = amp.clamp(0.06, 1.0) as f64;
                            let bh = clamped * (vb_h - 8.0);
                            let x = idx as f64 * step_x + (step_x - bar_w) * 0.5;
                            let y = (vb_h - bh) * 0.5;
                            let played = ((idx as f64 / bar_count as f64) * 100.0) <= head_pct;
                            let fill = if played {
                                "var(--cw-accent-primary)"
                            } else {
                                "rgba(148, 163, 184, 0.48)"
                            };
                            rsx! {
                                rect {
                                    key: "pk-{idx}",
                                    x: "{x:.1}",
                                    y: "{y:.1}",
                                    width: "{bar_w:.1}",
                                    height: "{bh:.1}",
                                    rx: "1.4",
                                    fill: "{fill}",
                                }
                            }
                        }
                    }
                }

                span {
                    class: "cw-waveform-playhead",
                    style: "left:{head_pct:.2}%;",
                }
            }
        }
    }
}
