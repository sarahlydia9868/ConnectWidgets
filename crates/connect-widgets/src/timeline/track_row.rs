use std::rc::Rc;

use dioxus::prelude::*;

use super::model::{
    clamp_trimmed_segment, time_from_pointer_x, track_color_rgb, TimelineSegment, TimelineTrack,
    TrimEdge,
};
use crate::icons::{Icon, IconName};
use crate::input::{Button, ButtonVariant, ControlSize};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum TimelineDrag {
    Idle,
    Scrub,
    Trim {
        track_idx: usize,
        seg_idx: usize,
        edge: TrimEdge,
        orig_start: f64,
        orig_end: f64,
    },
}

pub(super) fn apply_timeline_pointer(
    cx: f64,
    state: TimelineDrag,
    bounds: Option<(f64, f64)>,
    safe_dur: f64,
    mut hover_time: Signal<Option<f64>>,
    on_scrub: EventHandler<f64>,
    on_trim_segment: Option<EventHandler<(usize, usize, f64, f64)>>,
) {
    let Some((ox, w)) = bounds else {
        return;
    };
    let t = time_from_pointer_x(cx, ox, w, safe_dur);
    hover_time.set(Some(t));
    match state {
        TimelineDrag::Scrub => on_scrub.call(t),
        TimelineDrag::Trim {
            track_idx,
            seg_idx,
            edge,
            orig_start,
            orig_end,
        } => {
            if let Some(cb) = &on_trim_segment {
                let (ns, ne) = clamp_trimmed_segment(orig_start, orig_end, edge, t, safe_dur, 0.4);
                cb.call((track_idx, seg_idx, ns, ne));
            }
        }
        TimelineDrag::Idle => {}
    }
}

pub(super) fn begin_timeline_scrub(
    cx: f64,
    safe_dur: f64,
    mut drag: Signal<TimelineDrag>,
    ruler_el: Signal<Option<Rc<MountedData>>>,
    mut lane_bounds: Signal<Option<(f64, f64)>>,
    on_scrub: EventHandler<f64>,
) {
    drag.set(TimelineDrag::Scrub);
    if let Some((ox, w)) = lane_bounds() {
        on_scrub.call(time_from_pointer_x(cx, ox, w, safe_dur));
    }
    spawn(async move {
        if let Some(el) = ruler_el() {
            if let Ok(r) = el.get_client_rect().await {
                lane_bounds.set(Some((r.origin.x, r.size.width)));
                on_scrub.call(time_from_pointer_x(cx, r.origin.x, r.size.width, safe_dur));
            }
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn render_segment_item(
    track_idx: usize,
    seg_idx: usize,
    seg: &TimelineSegment,
    duration: f64,
    playhead: f64,
    playing: bool,
    mut drag: Signal<TimelineDrag>,
    ruler_el: Signal<Option<Rc<MountedData>>>,
    mut lane_bounds: Signal<Option<(f64, f64)>>,
    on_select_segment: Option<EventHandler<(usize, usize)>>,
    has_trim: bool,
) -> Element {
    let left_pct = ((seg.start / duration) * 100.0).clamp(0.0, 99.0);
    let width_pct = (((seg.end - seg.start) / duration) * 100.0).clamp(2.5, 100.0 - left_pct);
    let seg_id = seg.id.clone();
    let seg_lbl = seg.label.clone();
    let seg_det = seg.detail.clone();
    let selected = seg.selected;
    let playing_through = playing && playhead >= seg.start && playhead <= seg.end;
    let orig_s = seg.start;
    let orig_e = seg.end;

    rsx! {
        div {
            key: "{seg_id}",
            role: "button",
            tabindex: "0",
            "data-selected": "{selected}",
            "data-playing-through": "{playing_through}",
            class: "cw-tl-segment",
            style: "left:{left_pct:.3}%;width:{width_pct:.3}%;",
            onmousedown: move |evt| evt.stop_propagation(),
            ontouchstart: move |evt| evt.stop_propagation(),
            onclick: move |evt| {
                evt.stop_propagation();
                if let Some(cb) = &on_select_segment {
                    cb.call((track_idx, seg_idx));
                }
            },
            span { class: "cw-tl-seg-bar" }

            if has_trim {
                for edge in [TrimEdge::Start, TrimEdge::End] {
                    {
                        let edge_cls = match edge {
                            TrimEdge::Start => "cw-tl-trim cw-tl-trim-start",
                            TrimEdge::End => "cw-tl-trim cw-tl-trim-end",
                        };
                        let edge_lbl = match edge {
                            TrimEdge::Start => "Trim segment start",
                            TrimEdge::End => "Trim segment end",
                        };
                        rsx! {
                            div {
                                key: "{edge_lbl}",
                                aria_label: "{edge_lbl}",
                                class: "{edge_cls}",
                                onclick: move |evt| evt.stop_propagation(),
                                onmousedown: move |evt| {
                                    evt.stop_propagation();
                                    evt.prevent_default();
                                    if let Some(cb) = &on_select_segment {
                                        cb.call((track_idx, seg_idx));
                                    }
                                    drag.set(TimelineDrag::Trim {
                                        track_idx,
                                        seg_idx,
                                        edge,
                                        orig_start: orig_s,
                                        orig_end: orig_e,
                                    });
                                    spawn(async move {
                                        if let Some(el) = ruler_el() {
                                            if let Ok(r) = el.get_client_rect().await {
                                                lane_bounds.set(Some((r.origin.x, r.size.width)));
                                            }
                                        }
                                    });
                                },
                                span {
                                    style: "width:3px;height:15px;border-radius:999px;background:rgba(255,255,255,0.85);",
                                }
                            }
                        }
                    }
                }
            }

            span {
                class: "cw-text-xs cw-text-fg cw-truncate",
                style: "font-weight:700;",
                "{seg_lbl}"
            }
            if let Some(det) = seg_det {
                span {
                    class: "cw-mono cw-text-xs cw-text-muted cw-truncate",
                    "{det}"
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_timeline_track_row(
    track_idx: usize,
    track: &TimelineTrack,
    safe_dur: f64,
    playhead: f64,
    playing: bool,
    drag: Signal<TimelineDrag>,
    ruler_el: Signal<Option<Rc<MountedData>>>,
    lane_bounds: Signal<Option<(f64, f64)>>,
    on_scrub: EventHandler<f64>,
    on_select_segment: Option<EventHandler<(usize, usize)>>,
    on_trim_segment: Option<EventHandler<(usize, usize, f64, f64)>>,
    on_remove_track: Option<EventHandler<String>>,
    on_empty_track_action: Option<EventHandler<String>>,
) -> Element {
    let rgb_str = track_color_rgb(&track.color_hex);
    let track_id = track.id.clone();
    let rm_id = track.id.clone();
    let cta_id = track.id.clone();
    let track_lbl = track.label.clone();
    let track_icon = track.icon;
    let removable = track.removable && on_remove_track.is_some();
    let empty_prompt = track.empty_prompt.clone();
    let empty_action = track.empty_action_label.clone();

    rsx! {
        div {
            key: "{track_id}",
            class: "cw-tl-row",
            style: "--cw-track-rgb:{rgb_str};",
            div {
                class: "cw-tl-gutter",
                div {
                    class: "cw-row cw-truncate",
                    style: "gap:7px;",
                    span {
                        style: "width:24px;height:24px;border-radius:7px;background:rgba({rgb_str},0.2);\
                                border:1px solid rgba({rgb_str},0.42);color:rgb({rgb_str});\
                                display:flex;align-items:center;justify-content:center;flex-shrink:0;",
                        Icon { name: track_icon, size: 13 }
                    }
                    span {
                        class: "cw-text-xs cw-text-muted cw-truncate",
                        style: "font-weight:600;",
                        "{track_lbl}"
                    }
                }
                if removable {
                    button {
                        r#type: "button",
                        aria_label: "Remove {track_lbl} track",
                        title: "Remove track",
                        class: "cw-tl-remove",
                        onclick: move |_| {
                            if let Some(cb) = &on_remove_track {
                                cb.call(rm_id.clone());
                            }
                        },
                        Icon { name: IconName::Trash, size: 12 }
                    }
                }
            }

            div {
                class: "cw-tl-lane",
                onmousedown: move |evt| {
                    evt.prevent_default();
                    begin_timeline_scrub(
                        evt.data().client_coordinates().x,
                        safe_dur,
                        drag,
                        ruler_el,
                        lane_bounds,
                        on_scrub,
                    );
                },
                ontouchstart: move |evt| {
                    if let Some(t) = evt.data().touches().first() {
                        begin_timeline_scrub(
                            t.client_coordinates().x,
                            safe_dur,
                            drag,
                            ruler_el,
                            lane_bounds,
                            on_scrub,
                        );
                    }
                },
                if track.segments.is_empty() {
                    div {
                        class: "cw-row",
                        style: "height:100%;justify-content:center;padding:0 10px;gap:10px;",
                        if let Some(prompt) = empty_prompt {
                            span { class: "cw-text-xs cw-text-subtle cw-truncate", "{prompt}" }
                        }
                        if let Some(act_lbl) = empty_action {
                            div {
                                onmousedown: move |evt| evt.stop_propagation(),
                                Button {
                                    size: ControlSize::Sm,
                                    variant: ButtonVariant::Standard,
                                    onclick: move |_| {
                                        if let Some(cb) = &on_empty_track_action {
                                            cb.call(cta_id.clone());
                                        }
                                    },
                                    "{act_lbl}"
                                }
                            }
                        }
                    }
                } else {
                    for (seg_idx, seg) in track.segments.iter().enumerate() {
                        {render_segment_item(
                            track_idx,
                            seg_idx,
                            seg,
                            safe_dur,
                            playhead,
                            playing,
                            drag,
                            ruler_el,
                            lane_bounds,
                            on_select_segment,
                            on_trim_segment.is_some(),
                        )}
                    }
                }
            }
        }
    }
}
