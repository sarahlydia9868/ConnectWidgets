use std::rc::Rc;

use dioxus::prelude::*;

use super::drag::{
    begin_segment_move, begin_timeline_scrub, begin_track_reorder, select_segment_in_tracks,
    ActiveSegmentPreview, TimelineDrag,
};
use super::model::{
    track_color_rgb, SegmentSwapPreview, TimelineLeading, TimelineSegment, TimelineTrack, TrimEdge,
};
use crate::icons::{Icon, IconName};
use crate::input::{Button, ButtonVariant, ControlSize};

fn render_leading_media(leading: &TimelineLeading, rgb_str: &str, box_px: u32) -> Element {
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
fn render_segment_item(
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

fn render_segment_swap_preview(preview: &SegmentSwapPreview, duration: f64) -> Element {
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

#[allow(clippy::too_many_arguments)]
pub(super) fn render_timeline_track_row(
    track_idx: usize,
    track_count: usize,
    row_y: f64,
    is_row_dragging: bool,
    track: &TimelineTrack,
    safe_dur: f64,
    playhead: f64,
    playing: bool,
    drag: Signal<TimelineDrag>,
    seg_preview: Signal<Option<ActiveSegmentPreview>>,
    swap_glide_seg: Signal<Option<String>>,
    live_tracks: Signal<Vec<TimelineTrack>>,
    ruler_el: Signal<Option<Rc<MountedData>>>,
    lane_bounds: Signal<Option<(f64, f64)>>,
    tracks_el: Signal<Option<Rc<MountedData>>>,
    tracks_bounds: Signal<Option<(f64, f64)>>,
    on_scrub: EventHandler<f64>,
    on_select_segment: Option<EventHandler<(usize, usize)>>,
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
    let can_reorder = allow_track_reorder && track.draggable && track_count > 1;
    let removable = track.removable && on_remove_track.is_some();
    let empty_prompt = track.empty_prompt.clone();
    let empty_action = track.empty_action_label.clone();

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

    rsx! {
        div {
            key: "{track_id}",
            "data-dragging": "{is_row_dragging}",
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
                                allow_segment_trim,
                                allow_segment_move,
                                swap_target_id.as_deref(),
                            )
                        }
                    }
                }
            }
        }
    }
}
