use std::rc::Rc;

use dioxus::prelude::*;

use super::keyframes::{
    clamp_work_area_edge, move_keyframe_time, snap_timeline_time, TimelineKeyframe, WorkAreaEdge,
};
use super::model::{
    clamp_trimmed_segment_bounded, move_and_swap_segment_with_preview, target_track_index_from_y,
    time_from_pointer_x, SegmentSwapPreview, TimelineSegment, TimelineTrack, TrimEdge,
    TIMELINE_ROW_HEIGHT, TIMELINE_ROW_PITCH,
};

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
    MoveKeyframe {
        track_idx: usize,
        kf_idx: usize,
    },
    WorkArea {
        edge: WorkAreaEdge,
    },
    ReorderTrack {
        track_idx: usize,
        grab_offset_y: f64,
        drag_y: f64,
    },
}

#[derive(Clone, PartialEq)]
pub(super) struct ActiveSegmentPreview {
    pub track_idx: usize,
    pub preview: SegmentSwapPreview,
}

pub(super) fn end_timeline_drag(
    mut drag: Signal<TimelineDrag>,
    mut seg_preview: Signal<Option<ActiveSegmentPreview>>,
) {
    drag.set(TimelineDrag::Idle);
    seg_preview.set(None);
}

pub(super) fn select_segment_in_tracks(
    mut live_tracks: Signal<Vec<TimelineTrack>>,
    track_idx: usize,
    seg_idx: usize,
) {
    let mut list = live_tracks.write();
    for (ti, tr) in list.iter_mut().enumerate() {
        for (si, seg) in tr.segments.iter_mut().enumerate() {
            seg.selected = ti == track_idx && si == seg_idx;
        }
    }
}

pub(super) fn select_keyframe_in_tracks(
    mut live_tracks: Signal<Vec<TimelineTrack>>,
    track_idx: usize,
    kf_idx: usize,
) {
    let mut list = live_tracks.write();
    for (ti, tr) in list.iter_mut().enumerate() {
        for (ki, kf) in tr.keyframes.iter_mut().enumerate() {
            kf.selected = ti == track_idx && ki == kf_idx;
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn apply_timeline_pointer(
    cx: f64,
    cy: f64,
    mut drag: Signal<TimelineDrag>,
    mut seg_preview: Signal<Option<ActiveSegmentPreview>>,
    mut swap_glide_seg: Signal<Option<String>>,
    mut swap_glide_seq: Signal<u64>,
    lane_bounds: Option<(f64, f64)>,
    tracks_bounds: Option<(f64, f64)>,
    mut live_tracks: Signal<Vec<TimelineTrack>>,
    mut live_work_area: Signal<Option<(f64, f64)>>,
    safe_dur: f64,
    snap_fps: Option<u32>,
    mut hover_time: Signal<Option<f64>>,
    on_scrub: EventHandler<f64>,
    on_trim_segment: Option<EventHandler<(usize, usize, f64, f64)>>,
    on_move_segments: Option<EventHandler<(usize, Vec<TimelineSegment>, usize)>>,
    on_change_keyframes: Option<EventHandler<(usize, Vec<TimelineKeyframe>)>>,
    on_work_area_change: Option<EventHandler<(f64, f64)>>,
    on_reorder_track: Option<EventHandler<(usize, usize)>>,
) {
    let state = drag();
    if let TimelineDrag::ReorderTrack {
        track_idx,
        grab_offset_y,
        ..
    } = state
    {
        if let Some((oy, total_h)) = tracks_bounds {
            let count = live_tracks.read().len();
            let max_y = (count.saturating_sub(1) as f64) * TIMELINE_ROW_PITCH;
            let next_drag_y = (cy - oy - grab_offset_y).clamp(0.0, max_y);
            let candidate_idx = target_track_index_from_y(cy, oy, total_h, count, track_idx);
            let mut final_idx = track_idx;

            if candidate_idx != track_idx && candidate_idx < count {
                let target_draggable = live_tracks
                    .read()
                    .get(candidate_idx)
                    .is_some_and(|t| t.draggable);
                if target_draggable {
                    {
                        let mut list = live_tracks.write();
                        if track_idx < list.len() && candidate_idx < list.len() {
                            let moved = list.remove(track_idx);
                            list.insert(candidate_idx, moved);
                            final_idx = candidate_idx;
                        }
                    }
                    if final_idx != track_idx {
                        if let Some(cb) = &on_reorder_track {
                            cb.call((track_idx, final_idx));
                        }
                    }
                }
            }

            drag.set(TimelineDrag::ReorderTrack {
                track_idx: final_idx,
                grab_offset_y,
                drag_y: next_drag_y,
            });
        }
        return;
    }

    let Some((ox, w)) = lane_bounds else {
        return;
    };
    let raw_t = time_from_pointer_x(cx, ox, w, safe_dur);
    let snapped_t = snap_timeline_time(raw_t, snap_fps, safe_dur);
    hover_time.set(Some(snapped_t));

    match state {
        TimelineDrag::Scrub => on_scrub.call(snapped_t),
        TimelineDrag::WorkArea { edge } => {
            if let Some((w_in, w_out)) = live_work_area() {
                let next_wa =
                    clamp_work_area_edge(w_in, w_out, edge, raw_t, snap_fps, safe_dur, 0.4);
                live_work_area.set(Some(next_wa));
                if let Some(cb) = &on_work_area_change {
                    cb.call(next_wa);
                }
            }
        }
        TimelineDrag::Trim {
            track_idx,
            seg_idx,
            edge,
            orig_start,
            orig_end,
            min_bound,
            max_bound,
        } => {
            let (ns, ne) = clamp_trimmed_segment_bounded(
                orig_start, orig_end, edge, snapped_t, min_bound, max_bound, 0.3,
            );
            if let Some(tr) = live_tracks.write().get_mut(track_idx) {
                if let Some(seg) = tr.segments.get_mut(seg_idx) {
                    seg.start = ns;
                    seg.end = ne;
                }
            }
            if let Some(cb) = &on_trim_segment {
                cb.call((track_idx, seg_idx, ns, ne));
            }
        }
        TimelineDrag::MoveSegment {
            track_idx,
            seg_idx,
            grab_offset,
        } => {
            let adj_t = if snap_fps.is_some() {
                snap_timeline_time(raw_t - grab_offset, snap_fps, safe_dur) + grab_offset
            } else {
                raw_t
            };
            let maybe_out = {
                let tracks_ref = live_tracks.read();
                tracks_ref.get(track_idx).map(|tr| {
                    move_and_swap_segment_with_preview(
                        &tr.segments,
                        seg_idx,
                        adj_t,
                        grab_offset,
                        safe_dur,
                    )
                })
            };
            if let Some(outcome) = maybe_out {
                let active_id = outcome
                    .segments
                    .get(outcome.active_index)
                    .map(|s| s.id.clone());
                if let Some(tr) = live_tracks.write().get_mut(track_idx) {
                    tr.segments = outcome.segments.clone();
                }
                seg_preview.set(outcome.preview.map(|preview| ActiveSegmentPreview {
                    track_idx,
                    preview,
                }));
                if outcome.swapped {
                    if let Some(id_str) = active_id {
                        let next_seq = *swap_glide_seq.peek() + 1;
                        swap_glide_seq.set(next_seq);
                        swap_glide_seg.set(Some(id_str));
                        spawn(async move {
                            let mut timer = document::eval(
                                "setTimeout(() => { dioxus.send(true); }, 230);",
                            );
                            let _ = timer.recv::<bool>().await;
                            if *swap_glide_seq.peek() == next_seq {
                                swap_glide_seg.set(None);
                            }
                        });
                    }
                }
                if outcome.active_index != seg_idx {
                    drag.set(TimelineDrag::MoveSegment {
                        track_idx,
                        seg_idx: outcome.active_index,
                        grab_offset,
                    });
                }
                if let Some(cb) = &on_move_segments {
                    cb.call((track_idx, outcome.segments, outcome.active_index));
                }
            }
        }
        TimelineDrag::MoveKeyframe { track_idx, kf_idx } => {
            let maybe_kf = {
                let tracks_ref = live_tracks.read();
                tracks_ref
                    .get(track_idx)
                    .map(|tr| move_keyframe_time(&tr.keyframes, kf_idx, raw_t, snap_fps, safe_dur))
            };
            if let Some((updated_kfs, next_idx)) = maybe_kf {
                if let Some(tr) = live_tracks.write().get_mut(track_idx) {
                    tr.keyframes = updated_kfs.clone();
                }
                if next_idx != kf_idx {
                    drag.set(TimelineDrag::MoveKeyframe {
                        track_idx,
                        kf_idx: next_idx,
                    });
                }
                if let Some(cb) = &on_change_keyframes {
                    cb.call((track_idx, updated_kfs));
                }
            }
        }
        TimelineDrag::Idle | TimelineDrag::ReorderTrack { .. } => {}
    }
}

pub(super) fn begin_timeline_scrub(
    cx: f64,
    safe_dur: f64,
    snap_fps: Option<u32>,
    mut drag: Signal<TimelineDrag>,
    ruler_el: Signal<Option<Rc<MountedData>>>,
    mut lane_bounds: Signal<Option<(f64, f64)>>,
    on_scrub: EventHandler<f64>,
) {
    drag.set(TimelineDrag::Scrub);
    if let Some((ox, w)) = lane_bounds() {
        let raw_t = time_from_pointer_x(cx, ox, w, safe_dur);
        on_scrub.call(snap_timeline_time(raw_t, snap_fps, safe_dur));
    }
    spawn(async move {
        if let Some(el) = ruler_el() {
            if let Ok(r) = el.get_client_rect().await {
                lane_bounds.set(Some((r.origin.x, r.size.width)));
                let raw_t = time_from_pointer_x(cx, r.origin.x, r.size.width, safe_dur);
                on_scrub.call(snap_timeline_time(raw_t, snap_fps, safe_dur));
            }
        }
    });
}

#[allow(clippy::too_many_arguments)]
pub(super) fn begin_segment_move(
    cx: f64,
    track_idx: usize,
    seg_idx: usize,
    orig_s: f64,
    seg_len: f64,
    duration: f64,
    can_move: bool,
    mut drag: Signal<TimelineDrag>,
    mut seg_preview: Signal<Option<ActiveSegmentPreview>>,
    live_tracks: Signal<Vec<TimelineTrack>>,
    ruler_el: Signal<Option<Rc<MountedData>>>,
    mut lane_bounds: Signal<Option<(f64, f64)>>,
    on_select_segment: Option<EventHandler<(usize, usize)>>,
) {
    select_segment_in_tracks(live_tracks, track_idx, seg_idx);
    if let Some(cb) = &on_select_segment {
        cb.call((track_idx, seg_idx));
    }
    seg_preview.set(None);
    if !can_move {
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

pub(super) fn begin_track_reorder(
    cy: f64,
    track_idx: usize,
    track_count: usize,
    can_reorder: bool,
    mut drag: Signal<TimelineDrag>,
    tracks_el: Signal<Option<Rc<MountedData>>>,
    mut tracks_bounds: Signal<Option<(f64, f64)>>,
) {
    if !can_reorder {
        return;
    }
    let slot_y = (track_idx as f64) * TIMELINE_ROW_PITCH;
    let max_y = (track_count.saturating_sub(1) as f64) * TIMELINE_ROW_PITCH;
    let (init_offset, init_drag_y) = tracks_bounds()
        .map(|(oy, _)| {
            let rel_y = cy - oy;
            let off = (rel_y - slot_y).clamp(0.0, TIMELINE_ROW_HEIGHT);
            (off, (rel_y - off).clamp(0.0, max_y))
        })
        .unwrap_or((TIMELINE_ROW_HEIGHT * 0.5, slot_y));

    drag.set(TimelineDrag::ReorderTrack {
        track_idx,
        grab_offset_y: init_offset,
        drag_y: init_drag_y,
    });
    spawn(async move {
        if let Some(el) = tracks_el() {
            if let Ok(r) = el.get_client_rect().await {
                tracks_bounds.set(Some((r.origin.y, r.size.height)));
                if let TimelineDrag::ReorderTrack {
                    track_idx: cur_idx,
                    drag_y: cur_y,
                    ..
                } = drag()
                {
                    let cur_slot = (cur_idx as f64) * TIMELINE_ROW_PITCH;
                    let off = (cy - r.origin.y - cur_slot).clamp(0.0, TIMELINE_ROW_HEIGHT);
                    drag.set(TimelineDrag::ReorderTrack {
                        track_idx: cur_idx,
                        grab_offset_y: off,
                        drag_y: cur_y,
                    });
                }
            }
        }
    });
}
