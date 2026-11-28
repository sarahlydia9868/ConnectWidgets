use std::rc::Rc;

use dioxus::prelude::*;

use super::drag::{
    begin_segment_move, select_keyframe_in_tracks, select_segment_in_tracks, ActiveSegmentPreview,
    TimelineDrag,
};
use super::keyframes::TimelineKeyframe;
use super::model::{
    SegmentSwapPreview, TimelineLeading, TimelineSegment, TimelineTrack, TrimEdge,
};
use crate::icons::Icon;

pub(super) fn render_leading_media(
    leading: &TimelineLeading,
    rgb_str: &str,
    box_px: u32,
) -> Element {
    match leading {
        TimelineLeading::None => rsx! {},
        TimelineLeading::Icon(icon_name) => rsx! {
            span {
                class: "cw-tl-leading",
                style: "width:{box_px}px;height:{box_px}px;background:rgba({rgb_str},0.2);\
                        border:1px solid rgba({rgb_str},0.42);color:rgb({rgb_str});",
                Icon { name: *icon_name, size: 12 }
            }
        },
        TimelineLeading::Image(src) => rsx! {
            span {
                class: "cw-tl-leading",
                style: "width:{box_px}px;height:{box_px}px;border:1px solid rgba({rgb_str},0.45);",
                img {
                    src: "{src}",
                    alt: "",
                    class: "cw-tl-leading-img",
                }
            }
        },
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_segment_item(
    track_idx: usize,
    seg_idx: usize,
    seg: &TimelineSegment,
    rgb_str: &str,
    min_bound: f64,
    max_bound: f64,
    duration: f64,
    playhead: f64,
    playing: bool,
    mut drag: Signal<TimelineDrag>,
    seg_preview: Signal<Option<ActiveSegmentPreview>>,
    swap_glide_seg: Signal<Option<String>>,
    live_tracks: Signal<Vec<TimelineTrack>>,
    ruler_el: Signal<Option<Rc<MountedData>>>,
    mut lane_bounds: Signal<Option<(f64, f64)>>,
    on_select_segment: Option<EventHandler<(usize, usize)>>,
    allow_segment_trim: bool,
    allow_segment_move: bool,
    swap_target_id: Option<&str>,
) -> Element {
    let left_pct = ((seg.start / duration) * 100.0).clamp(0.0, 99.0);
    let width_pct = (((seg.end - seg.start) / duration) * 100.0).clamp(2.5, 100.0 - left_pct);
    let seg_id = seg.id.clone();
    let seg_lbl = seg.label.clone();
    let seg_det = seg.detail.clone();
    let seg_leading = seg.leading.clone();
    let selected = seg.selected;
    let can_move = allow_segment_move && seg.movable;
    let can_trim = allow_segment_trim && seg.trimmable;
    let playing_through = playing && playhead >= seg.start && playhead <= seg.end;
    let active_drag = drag();
    let is_seg_dragging = matches!(
        active_drag,
        TimelineDrag::MoveSegment {
            track_idx: ti,
            seg_idx: si,
            ..
        } if ti == track_idx && si == seg_idx
    );
    let is_seg_trimming = matches!(
        active_drag,
        TimelineDrag::Trim {
            track_idx: ti,
            seg_idx: si,
            ..
        } if ti == track_idx && si == seg_idx
    );
    let is_swap_gliding = swap_glide_seg().as_deref() == Some(seg_id.as_str());
    let is_swap_target = swap_target_id == Some(seg_id.as_str());
    let orig_s = seg.start;
    let orig_e = seg.end;
    let seg_len = (orig_e - orig_s).max(0.1);

    rsx! {
        div {
            key: "{seg_id}",
            role: "button",
            tabindex: "0",
            "data-selected": "{selected}",
            "data-movable": "{can_move}",
            "data-dragging": "{is_seg_dragging}",
            "data-trimming": "{is_seg_trimming}",
            "data-swap-glide": "{is_swap_gliding}",
            "data-swap-target": "{is_swap_target}",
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
                    can_move,
                    drag,
                    seg_preview,
                    live_tracks,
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
                        can_move,
                        drag,
                        seg_preview,
                        live_tracks,
                        ruler_el,
                        lane_bounds,
                        on_select_segment,
                    );
                }
            },
            onclick: move |evt| evt.stop_propagation(),
            span { class: "cw-tl-seg-bar" }

            if can_trim {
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
                                    select_segment_in_tracks(live_tracks, track_idx, seg_idx);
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

            {render_leading_media(&seg_leading, rgb_str, 18)}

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
pub(super) fn render_keyframe_marker(
    track_idx: usize,
    kf_idx: usize,
    kf: &TimelineKeyframe,
    duration: f64,
    can_edit_kf: bool,
    mut drag: Signal<TimelineDrag>,
    mut live_tracks: Signal<Vec<TimelineTrack>>,
    ruler_el: Signal<Option<Rc<MountedData>>>,
    mut lane_bounds: Signal<Option<(f64, f64)>>,
    on_change_keyframes: Option<EventHandler<(usize, Vec<TimelineKeyframe>)>>,
) -> Element {
    let pct = ((kf.time / duration) * 100.0).clamp(0.0, 100.0);
    let kf_id = kf.id.clone();
    let easing_str = kf.easing.as_str();
    let selected = kf.selected;
    let is_dragging = matches!(
        drag(),
        TimelineDrag::MoveKeyframe {
            track_idx: ti,
            kf_idx: ki,
        } if ti == track_idx && ki == kf_idx
    );
    let tooltip_txt = match &kf.label {
        Some(lbl) => format!("{lbl} ({easing_str}, {:.2}s)", kf.time),
        None => format!("Keyframe ({easing_str}, {:.2}s)", kf.time),
    };

    rsx! {
        button {
            key: "kf-{kf_id}",
            r#type: "button",
            title: "{tooltip_txt}",
            aria_label: "{tooltip_txt}",
            "data-easing": "{easing_str}",
            "data-selected": "{selected}",
            "data-dragging": "{is_dragging}",
            "data-editable": "{can_edit_kf}",
            class: "cw-tl-keyframe",
            style: "left:{pct:.3}%;",
            onclick: move |evt| evt.stop_propagation(),
            ondoubleclick: move |evt| {
                evt.stop_propagation();
                if !can_edit_kf {
                    return;
                }
                let mut updated: Option<Vec<TimelineKeyframe>> = None;
                if let Some(tr) = live_tracks.write().get_mut(track_idx) {
                    if let Some(item) = tr.keyframes.get_mut(kf_idx) {
                        item.easing = item.easing.cycle_next();
                        updated = Some(tr.keyframes.clone());
                    }
                }
                if let (Some(list), Some(cb)) = (updated, &on_change_keyframes) {
                    cb.call((track_idx, list));
                }
            },
            onmousedown: move |evt| {
                evt.stop_propagation();
                evt.prevent_default();
                select_keyframe_in_tracks(live_tracks, track_idx, kf_idx);
                if !can_edit_kf {
                    return;
                }
                drag.set(TimelineDrag::MoveKeyframe { track_idx, kf_idx });
                if lane_bounds().is_none() {
                    spawn(async move {
                        if let Some(el) = ruler_el() {
                            if let Ok(r) = el.get_client_rect().await {
                                lane_bounds.set(Some((r.origin.x, r.size.width)));
                            }
                        }
                    });
                }
            },
            span { class: "cw-tl-kf-glyph" }
        }
    }
}

pub(super) fn render_segment_swap_preview(preview: &SegmentSwapPreview, duration: f64) -> Element {
    let p_left = ((preview.start / duration) * 100.0).clamp(0.0, 99.0);
    let p_width = (((preview.end - preview.start) / duration) * 100.0).clamp(2.5, 100.0 - p_left);
    let lbl = preview.label.clone();

    rsx! {
        div {
            aria_hidden: "true",
            class: "cw-tl-seg-preview",
            style: "left:{p_left:.3}%;width:{p_width:.3}%;",
            span {
                class: "cw-text-xs cw-truncate",
                style: "font-weight:700;",
                "{lbl}"
            }
        }
    }
}
