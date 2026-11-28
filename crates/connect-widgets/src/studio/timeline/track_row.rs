use std::rc::Rc;

use dioxus::prelude::*;

use super::drag::{
    begin_timeline_scrub, begin_track_reorder, ActiveSegmentPreview, TimelineDrag,
};
use super::keyframes::{
    toggle_keyframe_at_time, KeyframeEasing, TimelineKeyframe, WorkAreaEdge,
};
use super::lane_items::{
    render_keyframe_marker, render_leading_media, render_segment_item, render_segment_swap_preview,
};
use super::model::{
    format_timecode, time_from_pointer_x, track_color_rgb, TimelineSegment, TimelineTrack,
};
use crate::icons::{Icon, IconName};
use crate::inputs::{Button, ButtonVariant, ControlSize};

#[allow(clippy::too_many_arguments)]
pub(super) fn render_timeline_ruler_row(
    add_track_slot: Option<Element>,
    safe_dur: f64,
    snap_fps: Option<u32>,
    ticks: usize,
    live_work_area: Option<(f64, f64)>,
    mut drag: Signal<TimelineDrag>,
    mut ruler_el: Signal<Option<Rc<MountedData>>>,
    mut lane_bounds: Signal<Option<(f64, f64)>>,
    on_scrub: EventHandler<f64>,
) -> Element {
    rsx! {
        div {
            class: "cw-tl-ruler-row",
            div {
                class: "cw-tl-gutter-head",
                if let Some(slot) = add_track_slot {
                    {slot}
                } else {
                    span { class: "cw-label-caps", "Tracks" }
                }
            }
            div {
                class: "cw-tl-ruler",
                onmounted: move |evt| {
                    let rc = evt.data();
                    ruler_el.set(Some(rc.clone()));
                    spawn(async move {
                        if let Ok(r) = rc.get_client_rect().await {
                            lane_bounds.set(Some((r.origin.x, r.size.width)));
                        }
                    });
                },
                onmousedown: move |evt| {
                    evt.prevent_default();
                    begin_timeline_scrub(
                        evt.data().client_coordinates().x,
                        safe_dur,
                        snap_fps,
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
                            snap_fps,
                            drag,
                            ruler_el,
                            lane_bounds,
                            on_scrub,
                        );
                    }
                },
                if let Some((w_in, w_out)) = live_work_area {
                    {
                        let wa_left = ((w_in / safe_dur) * 100.0).clamp(0.0, 100.0);
                        let wa_width = (((w_out - w_in) / safe_dur) * 100.0).clamp(1.0, 100.0 - wa_left);
                        rsx! {
                            div {
                                class: "cw-tl-work-area",
                                style: "left:{wa_left:.3}%;width:{wa_width:.3}%;",
                                span {
                                    aria_label: "Work area start",
                                    title: "Drag loop start",
                                    class: "cw-tl-wa-handle cw-tl-wa-in",
                                    onmousedown: move |evt| {
                                        evt.stop_propagation();
                                        evt.prevent_default();
                                        drag.set(TimelineDrag::WorkArea { edge: WorkAreaEdge::In });
                                    },
                                }
                                span {
                                    aria_label: "Work area end",
                                    title: "Drag loop end",
                                    class: "cw-tl-wa-handle cw-tl-wa-out",
                                    onmousedown: move |evt| {
                                        evt.stop_propagation();
                                        evt.prevent_default();
                                        drag.set(TimelineDrag::WorkArea { edge: WorkAreaEdge::Out });
                                    },
                                }
                            }
                        }
                    }
                }
                for i in 0..=ticks {
                    {
                        let t_val = safe_dur * (i as f64 / ticks as f64);
                        rsx! {
                            div {
                                key: "tick-{i}",
                                class: "cw-tl-tick",
                                span {
                                    class: "cw-mono cw-text-subtle",
                                    style: "font-size:10.5px;font-weight:600;",
                                    "{format_timecode(t_val)}"
                                }
                                span {
                                    style: "width:1px;height:5px;background:var(--cw-border-strong);",
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_timeline_track_row(
    track_idx: usize,
    track_count: usize,
    row_y: f64,
    is_row_dragging: bool,
    track: &TimelineTrack,
    safe_dur: f64,
    snap_fps: Option<u32>,
    playhead: f64,
    playing: bool,
    drag: Signal<TimelineDrag>,
    seg_preview: Signal<Option<ActiveSegmentPreview>>,
    swap_glide_seg: Signal<Option<String>>,
    mut live_tracks: Signal<Vec<TimelineTrack>>,
    mut kf_seq: Signal<u64>,
    ruler_el: Signal<Option<Rc<MountedData>>>,
    lane_bounds: Signal<Option<(f64, f64)>>,
    tracks_el: Signal<Option<Rc<MountedData>>>,
    tracks_bounds: Signal<Option<(f64, f64)>>,
    on_scrub: EventHandler<f64>,
    on_select_segment: Option<EventHandler<(usize, usize)>>,
    on_change_keyframes: Option<EventHandler<(usize, Vec<TimelineKeyframe>)>>,
    on_toggle_track_state: Option<EventHandler<(usize, bool, bool)>>,
    show_track_toggles: bool,
    allow_keyframe_edit: bool,
    allow_segment_trim: bool,
    allow_segment_move: bool,
    allow_track_reorder: bool,
    on_remove_track: Option<EventHandler<String>>,
    on_empty_track_action: Option<EventHandler<String>>,
) -> Element {
    let rgb_str = track_color_rgb(&track.color_hex);
    let track_id = track.id.clone();
    let rm_id = track.id.clone();
    let cta_id = track.id.clone();
    let track_lbl = track.label.clone();
    let is_visible = track.visible;
    let is_locked = track.locked;
    let can_reorder = allow_track_reorder && track.draggable && track_count > 1;
    let effective_move = allow_segment_move && !is_locked;
    let effective_trim = allow_segment_trim && !is_locked;
    let can_edit_kf = allow_keyframe_edit && !is_locked;
    let removable = track.removable && on_remove_track.is_some();
    let empty_prompt = track.empty_prompt.clone();
    let empty_action = track.empty_action_label.clone();
    let has_keyframes = !track.keyframes.is_empty();

    let row_preview = seg_preview().and_then(|ap| {
        if ap.track_idx == track_idx {
            Some(ap.preview)
        } else {
            None
        }
    });
    let swap_target_id = row_preview.as_ref().map(|p| p.target_seg_id.clone());

    let mut ordered_segs: Vec<(usize, &TimelineSegment)> =
        track.segments.iter().enumerate().collect();
    ordered_segs.sort_by(|(ia, a), (ib, b)| a.id.cmp(&b.id).then_with(|| ia.cmp(ib)));

    let kf_span = if track.keyframes.len() >= 2 {
        let min_t = track
            .keyframes
            .iter()
            .map(|k| k.time)
            .fold(f64::INFINITY, f64::min);
        let max_t = track
            .keyframes
            .iter()
            .map(|k| k.time)
            .fold(0.0_f64, f64::max);
        let l_pct = ((min_t / safe_dur) * 100.0).clamp(0.0, 100.0);
        let w_pct = (((max_t - min_t) / safe_dur) * 100.0).clamp(0.0, 100.0 - l_pct);
        Some((l_pct, w_pct))
    } else {
        None
    };

    let mut ordered_kfs: Vec<(usize, &TimelineKeyframe)> =
        track.keyframes.iter().enumerate().collect();
    ordered_kfs.sort_by(|(ia, a), (ib, b)| a.id.cmp(&b.id).then_with(|| ia.cmp(ib)));

    rsx! {
        div {
            key: "{track_id}",
            "data-dragging": "{is_row_dragging}",
            "data-locked": "{is_locked}",
            "data-muted-track": "{!is_visible}",
            class: "cw-tl-row",
            style: "transform:translateY({row_y:.1}px);--cw-track-rgb:{rgb_str};",
            div {
                "data-draggable": "{can_reorder}",
                title: if can_reorder { "Drag up or down to reorder track" } else { "" },
                class: "cw-tl-gutter",
                onmousedown: move |evt| {
                    if can_reorder {
                        evt.prevent_default();
                        begin_track_reorder(
                            evt.data().client_coordinates().y,
                            track_idx,
                            track_count,
                            can_reorder,
                            drag,
                            tracks_el,
                            tracks_bounds,
                        );
                    }
                },
                ontouchstart: move |evt| {
                    if can_reorder {
                        if let Some(t) = evt.data().touches().first() {
                            begin_track_reorder(
                                t.client_coordinates().y,
                                track_idx,
                                track_count,
                                can_reorder,
                                drag,
                                tracks_el,
                                tracks_bounds,
                            );
                        }
                    }
                },
                div {
                    class: "cw-row cw-truncate",
                    style: "gap:7px;min-width:0;flex:1 1 0%;",
                    {render_leading_media(&track.leading, &rgb_str, 22)}
                    span {
                        class: "cw-text-xs cw-text-muted cw-truncate",
                        style: "font-weight:600;",
                        "{track_lbl}"
                    }
                }
                div {
                    class: "cw-row",
                    style: "gap:2px;flex-shrink:0;",
                    if show_track_toggles {
                        button {
                            r#type: "button",
                            aria_label: if is_visible { "Hide {track_lbl} track" } else { "Show {track_lbl} track" },
                            title: if is_visible { "Hide track" } else { "Show track" },
                            "data-active": "{!is_visible}",
                            class: "cw-tl-state-btn",
                            onmousedown: move |evt| evt.stop_propagation(),
                            onclick: move |evt| {
                                evt.stop_propagation();
                                let next_vis = !is_visible;
                                if let Some(tr) = live_tracks.write().get_mut(track_idx) {
                                    tr.visible = next_vis;
                                }
                                if let Some(cb) = &on_toggle_track_state {
                                    cb.call((track_idx, next_vis, is_locked));
                                }
                            },
                            Icon { name: if is_visible { IconName::Eye } else { IconName::EyeOff }, size: 12 }
                        }
                        button {
                            r#type: "button",
                            aria_label: if is_locked { "Unlock {track_lbl} track" } else { "Lock {track_lbl} track" },
                            title: if is_locked { "Unlock track" } else { "Lock track" },
                            "data-active": "{is_locked}",
                            class: "cw-tl-state-btn",
                            onmousedown: move |evt| evt.stop_propagation(),
                            onclick: move |evt| {
                                evt.stop_propagation();
                                let next_lock = !is_locked;
                                if let Some(tr) = live_tracks.write().get_mut(track_idx) {
                                    tr.locked = next_lock;
                                }
                                if let Some(cb) = &on_toggle_track_state {
                                    cb.call((track_idx, is_visible, next_lock));
                                }
                            },
                            Icon { name: if is_locked { IconName::Lock } else { IconName::Unlock }, size: 12 }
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
            }

            div {
                class: "cw-tl-lane",
                ondoubleclick: move |evt| {
                    if !can_edit_kf || !has_keyframes {
                        return;
                    }
                    if let Some((ox, w)) = lane_bounds() {
                        let raw_t = time_from_pointer_x(evt.data().client_coordinates().x, ox, w, safe_dur);
                        let seq = *kf_seq.peek() + 1;
                        kf_seq.set(seq);
                        let mut next_list: Option<Vec<TimelineKeyframe>> = None;
                        if let Some(tr) = live_tracks.write().get_mut(track_idx) {
                            let updated = toggle_keyframe_at_time(
                                &tr.keyframes,
                                raw_t,
                                snap_fps,
                                safe_dur,
                                0.14,
                                format!("kf-auto-{seq}"),
                                KeyframeEasing::Ease,
                            );
                            tr.keyframes = updated.clone();
                            next_list = Some(updated);
                        }
                        if let (Some(list), Some(cb)) = (next_list, &on_change_keyframes) {
                            cb.call((track_idx, list));
                        }
                    }
                },
                onmousedown: move |evt| {
                    evt.prevent_default();
                    begin_timeline_scrub(
                        evt.data().client_coordinates().x,
                        safe_dur,
                        snap_fps,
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
                            snap_fps,
                            drag,
                            ruler_el,
                            lane_bounds,
                            on_scrub,
                        );
                    }
                },
                if track.segments.is_empty() && track.keyframes.is_empty() {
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
                    if let Some(preview) = &row_preview {
                        {render_segment_swap_preview(preview, safe_dur)}
                    }
                    for (seg_idx, seg) in ordered_segs {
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
                                &rgb_str,
                                min_b,
                                max_b,
                                safe_dur,
                                playhead,
                                playing,
                                drag,
                                seg_preview,
                                swap_glide_seg,
                                live_tracks,
                                ruler_el,
                                lane_bounds,
                                on_select_segment,
                                effective_trim,
                                effective_move,
                                swap_target_id.as_deref(),
                            )
                        }
                    }
                    if let Some((span_left, span_w)) = kf_span {
                        div {
                            aria_hidden: "true",
                            class: "cw-tl-kf-span",
                            style: "left:{span_left:.3}%;width:{span_w:.3}%;",
                        }
                    }
                    for (kf_idx, kf) in ordered_kfs {
                        {render_keyframe_marker(
                            track_idx,
                            kf_idx,
                            kf,
                            safe_dur,
                            can_edit_kf,
                            drag,
                            live_tracks,
                            ruler_el,
                            lane_bounds,
                            on_change_keyframes,
                        )}
                    }
                }
            }
        }
    }
}
