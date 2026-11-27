use std::rc::Rc;

use dioxus::prelude::*;

use super::model::{
    clamp_trimmed_segment_bounded, move_and_swap_segment, target_track_index_from_y,
    time_from_pointer_x, track_color_rgb, TimelineSegment, TimelineTrack, TrimEdge,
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
        min_bound: f64,
        max_bound: f64,
    },
    MoveSegment {
        track_idx: usize,
        seg_idx: usize,
        grab_offset: f64,
    },
    ReorderTrack {
        track_idx: usize,
    },
}

#[allow(clippy::too_many_arguments)]
pub(super) fn apply_timeline_pointer(
    cx: f64,
    cy: f64,
    mut drag: Signal<TimelineDrag>,
    lane_bounds: Option<(f64, f64)>,
    tracks_bounds: Option<(f64, f64)>,
    mut live_tracks: Signal<Vec<TimelineTrack>>,
    safe_dur: f64,
    mut hover_time: Signal<Option<f64>>,
    on_scrub: EventHandler<f64>,
    on_trim_segment: Option<EventHandler<(usize, usize, f64, f64)>>,
    on_move_segments: Option<EventHandler<(usize, Vec<TimelineSegment>, usize)>>,
    on_reorder_track: Option<EventHandler<(usize, usize)>>,
) {
    let state = drag();
    if let TimelineDrag::ReorderTrack { track_idx } = state {
        if let (Some((oy, total_h)), Some(cb)) = (tracks_bounds, &on_reorder_track) {
            let count = live_tracks.read().len();
            let next_idx = target_track_index_from_y(cy, oy, total_h, count, track_idx);
            if next_idx != track_idx && next_idx < count {
                {
                    let mut list = live_tracks.write();
                    if track_idx < list.len() && next_idx < list.len() {
                        let moved = list.remove(track_idx);
                        list.insert(next_idx, moved);
                    }
                }
                drag.set(TimelineDrag::ReorderTrack { track_idx: next_idx });
                cb.call((track_idx, next_idx));
            }
        }
        return;
    }

    let Some((ox, w)) = lane_bounds else {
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
            min_bound,
            max_bound,
        } => {
            if let Some(cb) = &on_trim_segment {
                let (ns, ne) = clamp_trimmed_segment_bounded(
                    orig_start, orig_end, edge, t, min_bound, max_bound, 0.4,
                );
                cb.call((track_idx, seg_idx, ns, ne));
            }
        }
        TimelineDrag::MoveSegment {
            track_idx,
            seg_idx,
            grab_offset,
        } => {
            if let Some(cb) = &on_move_segments {
                let maybe_next = {
                    let tracks_ref = live_tracks.read();
                    tracks_ref.get(track_idx).map(|tr| {
                        move_and_swap_segment(&tr.segments, seg_idx, t, grab_offset, safe_dur)
                    })
                };
                if let Some((updated_segs, new_idx)) = maybe_next {
                    if let Some(tr) = live_tracks.write().get_mut(track_idx) {
                        tr.segments = updated_segs.clone();
                    }
                    if new_idx != seg_idx {
                        drag.set(TimelineDrag::MoveSegment {
                            track_idx,
                            seg_idx: new_idx,
                            grab_offset,
                        });
                    }
                    cb.call((track_idx, updated_segs, new_idx));
                }
            }
        }
        TimelineDrag::Idle | TimelineDrag::ReorderTrack { .. } => {}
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
fn begin_segment_move(
    cx: f64,
    track_idx: usize,
    seg_idx: usize,
    orig_s: f64,
    seg_len: f64,
    duration: f64,
    has_move: bool,
    mut drag: Signal<TimelineDrag>,
    ruler_el: Signal<Option<Rc<MountedData>>>,
    mut lane_bounds: Signal<Option<(f64, f64)>>,
    on_select_segment: Option<EventHandler<(usize, usize)>>,
) {
    if let Some(cb) = &on_select_segment {
        cb.call((track_idx, seg_idx));
    }
    if !has_move {
        return;
    }
    let init_offset = lane_bounds()
        .map(|(ox, w)| {
            let pt = time_from_pointer_x(cx, ox, w, duration);
            (pt - orig_s).clamp(0.0, seg_len)
        })
        .unwrap_or(seg_len * 0.5);
    drag.set(TimelineDrag::MoveSegment {
        track_idx,
        seg_idx,
        grab_offset: init_offset,
    });
    if lane_bounds().is_none() {
        spawn(async move {
            if let Some(el) = ruler_el() {
                if let Ok(r) = el.get_client_rect().await {
                    lane_bounds.set(Some((r.origin.x, r.size.width)));
                    let pt = time_from_pointer_x(cx, r.origin.x, r.size.width, duration);
                    drag.set(TimelineDrag::MoveSegment {
                        track_idx,
                        seg_idx,
                        grab_offset: (pt - orig_s).clamp(0.0, seg_len),
                    });
                }
            }
        });
    }
}

fn begin_track_reorder(
    track_idx: usize,
    can_reorder: bool,
    mut drag: Signal<TimelineDrag>,
    tracks_el: Signal<Option<Rc<MountedData>>>,
    mut tracks_bounds: Signal<Option<(f64, f64)>>,
) {
    if !can_reorder {
        return;
    }
    drag.set(TimelineDrag::ReorderTrack { track_idx });
    spawn(async move {
        if let Some(el) = tracks_el() {
            if let Ok(r) = el.get_client_rect().await {
                tracks_bounds.set(Some((r.origin.y, r.size.height)));
            }
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn render_segment_item(
    track_idx: usize,
    seg_idx: usize,
    seg: &TimelineSegment,
    min_bound: f64,
    max_bound: f64,
    duration: f64,
    playhead: f64,
    playing: bool,
    mut drag: Signal<TimelineDrag>,
    ruler_el: Signal<Option<Rc<MountedData>>>,
    mut lane_bounds: Signal<Option<(f64, f64)>>,
    on_select_segment: Option<EventHandler<(usize, usize)>>,
    has_trim: bool,
    has_move: bool,
) -> Element {
    let left_pct = ((seg.start / duration) * 100.0).clamp(0.0, 99.0);
    let width_pct = (((seg.end - seg.start) / duration) * 100.0).clamp(2.5, 100.0 - left_pct);
    let seg_id = seg.id.clone();
    let seg_lbl = seg.label.clone();
    let seg_det = seg.detail.clone();
    let selected = seg.selected;
    let playing_through = playing && playhead >= seg.start && playhead <= seg.end;
    let is_seg_dragging = matches!(
        drag(),
        TimelineDrag::MoveSegment {
            track_idx: ti,
            seg_idx: si,
            ..
        } if ti == track_idx && si == seg_idx
    );
    let orig_s = seg.start;
    let orig_e = seg.end;
    let seg_len = (orig_e - orig_s).max(0.1);

    rsx! {
        div {
            key: "{seg_id}",
            role: "button",
            tabindex: "0",
            "data-selected": "{selected}",
            "data-dragging": "{is_seg_dragging}",
            "data-playing-through": "{playing_through}",
            class: "cw-tl-segment",
            style: "left:{left_pct:.3}%;width:{width_pct:.3}%;",
            onmousedown: move |evt| {
                evt.stop_propagation();
                evt.prevent_default();
                begin_segment_move(
                    evt.data().client_coordinates().x,
                    track_idx,
                    seg_idx,
                    orig_s,
                    seg_len,
                    duration,
                    has_move,
                    drag,
                    ruler_el,
                    lane_bounds,
                    on_select_segment,
                );
            },
            ontouchstart: move |evt| {
                evt.stop_propagation();
                if let Some(t) = evt.data().touches().first() {
                    begin_segment_move(
                        t.client_coordinates().x,
                        track_idx,
                        seg_idx,
                        orig_s,
                        seg_len,
                        duration,
                        has_move,
                        drag,
                        ruler_el,
                        lane_bounds,
                        on_select_segment,
                    );
                }
            },
            onclick: move |evt| evt.stop_propagation(),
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
                                        min_bound,
                                        max_bound,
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
    track_count: usize,
    track: &TimelineTrack,
    safe_dur: f64,
    playhead: f64,
    playing: bool,
    drag: Signal<TimelineDrag>,
    ruler_el: Signal<Option<Rc<MountedData>>>,
    lane_bounds: Signal<Option<(f64, f64)>>,
    tracks_el: Signal<Option<Rc<MountedData>>>,
    tracks_bounds: Signal<Option<(f64, f64)>>,
    on_scrub: EventHandler<f64>,
    on_select_segment: Option<EventHandler<(usize, usize)>>,
    on_trim_segment: Option<EventHandler<(usize, usize, f64, f64)>>,
    has_move_segments: bool,
    has_reorder_track: bool,
    on_remove_track: Option<EventHandler<String>>,
    on_empty_track_action: Option<EventHandler<String>>,
) -> Element {
    let rgb_str = track_color_rgb(&track.color_hex);
    let track_id = track.id.clone();
    let rm_id = track.id.clone();
    let cta_id = track.id.clone();
    let track_lbl = track.label.clone();
    let track_icon = track.icon;
    let can_reorder = has_reorder_track && track_count > 1;
    let removable = track.removable && on_remove_track.is_some();
    let empty_prompt = track.empty_prompt.clone();
    let empty_action = track.empty_action_label.clone();
    let is_row_dragging = matches!(
        drag(),
        TimelineDrag::ReorderTrack { track_idx: ti } if ti == track_idx
    );

    rsx! {
        div {
            key: "{track_id}",
            "data-dragging": "{is_row_dragging}",
            class: "cw-tl-row",
            style: "--cw-track-rgb:{rgb_str};",
            div {
                "data-draggable": "{can_reorder}",
                title: if can_reorder { "Drag up or down to reorder track" } else { "" },
                class: "cw-tl-gutter",
                onmousedown: move |evt| {
                    if can_reorder {
                        evt.prevent_default();
                        begin_track_reorder(track_idx, can_reorder, drag, tracks_el, tracks_bounds);
                    }
                },
                ontouchstart: move |_| {
                    if can_reorder {
                        begin_track_reorder(track_idx, can_reorder, drag, tracks_el, tracks_bounds);
                    }
                },
                div {
                    class: "cw-row cw-truncate",
                    style: "gap:5px;min-width:0;flex:1 1 0%;",
                    if can_reorder {
                        span {
                            aria_hidden: "true",
                            class: "cw-tl-grip",
                            Icon { name: IconName::GripVertical, size: 13 }
                        }
                    }
                    span {
                        style: "width:22px;height:22px;border-radius:7px;background:rgba({rgb_str},0.2);\
                                border:1px solid rgba({rgb_str},0.42);color:rgb({rgb_str});\
                                display:flex;align-items:center;justify-content:center;flex-shrink:0;",
                        Icon { name: track_icon, size: 12 }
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
                        onmousedown: move |evt| evt.stop_propagation(),
                        ontouchstart: move |evt| evt.stop_propagation(),
                        onclick: move |evt| {
                            evt.stop_propagation();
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
                        {
                            let min_b = if seg_idx == 0 {
                                0.0
                            } else {
                                track.segments[seg_idx - 1].end
                            };
                            let max_b = if seg_idx + 1 < track.segments.len() {
                                track.segments[seg_idx + 1].start
                            } else {
                                safe_dur
                            };
                            render_segment_item(
                                track_idx,
                                seg_idx,
                                seg,
                                min_b,
                                max_b,
                                safe_dur,
                                playhead,
                                playing,
                                drag,
                                ruler_el,
                                lane_bounds,
                                on_select_segment,
                                on_trim_segment.is_some(),
                                has_move_segments,
                            )
                        }
                    }
                }
            }
        }
    }
}
