use std::rc::Rc;

use dioxus::prelude::*;

use super::drag::{
    apply_timeline_pointer, begin_timeline_scrub, end_timeline_drag, ActiveSegmentPreview,
    TimelineDrag,
};
use super::keyframes::{clamp_work_area, snap_timeline_time, TimelineKeyframe};
use super::model::{
    format_timecode_tenths, time_from_pointer_x, TimelineSegment, TimelineTrack,
    TIMELINE_GUTTER_WIDTH, TIMELINE_ROW_GAP, TIMELINE_ROW_HEIGHT, TIMELINE_ROW_PITCH,
};
use super::track_row::{render_timeline_ruler_row, render_timeline_track_row};
use crate::icons::IconName;
use crate::inputs::{ButtonVariant, ControlSize, IconButton};
use crate::navigation::{SegmentedControl, TabOption};

#[component]
pub fn StudioTimeline(
    #[props(default = 12.0)] duration: f64,
    playhead: f64,
    on_scrub: EventHandler<f64>,
    tracks: Vec<TimelineTrack>,
    #[props(default)] tabs: Vec<TabOption>,
    #[props(default)] active_tab: String,
    #[props(default)] on_tab_change: Option<EventHandler<String>>,
    #[props(default = false)] playing: bool,
    #[props(default = true)] loop_playback: bool,
    #[props(default)] snap_fps: Option<u32>,
    #[props(default)] work_area: Option<(f64, f64)>,
    #[props(default)] on_work_area_change: Option<EventHandler<(f64, f64)>>,
    #[props(default = 1.0)] zoom_level: f64,
    #[props(default = false)] show_track_toggles: bool,
    #[props(default = true)] allow_keyframe_edit: bool,
    #[props(default = true)] allow_track_reorder: bool,
    #[props(default = true)] allow_segment_move: bool,
    #[props(default = true)] allow_segment_trim: bool,
    #[props(default)] on_toggle_play: Option<EventHandler<bool>>,
    #[props(default)] on_select_segment: Option<EventHandler<(usize, usize)>>,
    #[props(default)] on_trim_segment: Option<EventHandler<(usize, usize, f64, f64)>>,
    #[props(default)] on_move_segments: Option<EventHandler<(usize, Vec<TimelineSegment>, usize)>>,
    #[props(default)] on_change_keyframes: Option<EventHandler<(usize, Vec<TimelineKeyframe>)>>,
    #[props(default)] on_toggle_track_state: Option<EventHandler<(usize, bool, bool)>>,
    #[props(default)] on_reorder_track: Option<EventHandler<(usize, usize)>>,
    #[props(default)] on_remove_track: Option<EventHandler<String>>,
    #[props(default)] on_empty_track_action: Option<EventHandler<String>>,
    #[props(default)] add_track_slot: Option<Element>,
    #[props(default)] header_actions: Option<Element>,
    #[props(default = 6)] tick_count: usize,
) -> Element {
    let safe_dur = duration.max(0.5);
    let clamped_playhead = playhead.clamp(0.0, safe_dur);
    let zoom = zoom_level.clamp(1.0, 4.0);
    let ticks = ((tick_count.clamp(3, 12) as f64) * zoom.sqrt()).round() as usize;
    let normalized_wa = work_area.map(|(i, o)| clamp_work_area(i, o, safe_dur, 0.4));

    let ruler_el: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let mut lane_bounds: Signal<Option<(f64, f64)>> = use_signal(|| None);
    let mut tracks_el: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let mut tracks_bounds: Signal<Option<(f64, f64)>> = use_signal(|| None);
    let mut hover_time: Signal<Option<f64>> = use_signal(|| None);
    let drag = use_signal(|| TimelineDrag::Idle);
    let seg_preview: Signal<Option<ActiveSegmentPreview>> = use_signal(|| None);
    let swap_glide_seg: Signal<Option<String>> = use_signal(|| None);
    let swap_glide_seq = use_signal(|| 0_u64);
    let kf_seq = use_signal(|| 0_u64);
    let mut prev_tracks_prop = use_signal(|| tracks.clone());
    let mut live_tracks = use_signal(|| tracks.clone());
    let mut prev_wa_prop = use_signal(|| normalized_wa);
    let mut live_work_area = use_signal(|| normalized_wa);
    let mut live_playhead = use_signal(|| clamped_playhead);
    let mut live_playing = use_signal(|| playing);
    let mut playback_run = use_signal(|| 0_u64);

    if *prev_tracks_prop.peek() != tracks {
        prev_tracks_prop.set(tracks.clone());
        live_tracks.set(tracks);
    }
    if *prev_wa_prop.peek() != normalized_wa {
        prev_wa_prop.set(normalized_wa);
        live_work_area.set(normalized_wa);
    }
    if (*live_playhead.peek() - clamped_playhead).abs() > 1e-4 {
        live_playhead.set(clamped_playhead);
    }
    if *live_playing.peek() != playing {
        live_playing.set(playing);
    }

    use_effect(use_reactive!(|(playing,)| {
        let current_run = *playback_run.peek() + 1;
        playback_run.set(current_run);
        if !playing {
            return;
        }
        let (loop_start, loop_end) = live_work_area().unwrap_or((0.0, safe_dur));
        if *live_playhead.peek() >= loop_end - 0.02 || *live_playhead.peek() < loop_start {
            live_playhead.set(loop_start);
            on_scrub.call(loop_start);
        }
        spawn(async move {
            let mut eval = document::eval(
                r#"
                let prev = performance.now();
                let stopped = false;
                const minInterval = (window.matchMedia && window.matchMedia('(max-width: 768px), (pointer: coarse)').matches) ? 32.0 : 16.0;
                dioxus.recv().then(() => { stopped = true; }).catch(() => { stopped = true; });
                const step = (now) => {
                    if (stopped) return;
                    if (document.visibilityState === 'hidden') {
                        prev = now;
                        requestAnimationFrame(step);
                        return;
                    }
                    const elapsed = now - prev;
                    if (elapsed < minInterval) {
                        requestAnimationFrame(step);
                        return;
                    }
                    const dt = Math.min(Math.max(elapsed / 1000, 0), 0.1);
                    prev = now;
                    dioxus.send(dt);
                    requestAnimationFrame(step);
                };
                requestAnimationFrame(step);
                "#,
            );
            while let Ok(dt) = eval.recv::<f64>().await {
                if *playback_run.peek() != current_run || !*live_playing.peek() {
                    let _ = eval.send(true);
                    break;
                }
                if matches!(*drag.peek(), TimelineDrag::Idle) {
                    let (w_in, w_out) = (*live_work_area.peek()).unwrap_or((0.0, safe_dur));
                    let span = (w_out - w_in).max(0.1);
                    let cur = *live_playhead.peek();
                    let mut next = cur + dt;
                    if next >= w_out {
                        if loop_playback {
                            next = w_in + ((next - w_in) % span);
                        } else {
                            next = w_out;
                            live_playing.set(false);
                            live_playhead.set(next);
                            on_scrub.call(next);
                            if let Some(cb) = &on_toggle_play {
                                cb.call(false);
                            }
                            let _ = eval.send(true);
                            break;
                        }
                    }
                    live_playhead.set(next);
                    on_scrub.call(next);
                }
            }
            let _ = eval.send(true);
        });
    }));

    let active_drag = drag();
    let is_dragging = !matches!(active_drag, TimelineDrag::Idle);
    let shield_cursor = match active_drag {
        TimelineDrag::Idle => "",
        TimelineDrag::Scrub
        | TimelineDrag::MoveSegment { .. }
        | TimelineDrag::MoveKeyframe { .. }
        | TimelineDrag::ReorderTrack { .. } => "var(--cw-cursor-grabbing)",
        TimelineDrag::Trim { .. } | TimelineDrag::WorkArea { .. } => "ew-resize",
    };

    let gutter_px = if show_track_toggles {
        TIMELINE_GUTTER_WIDTH + 28.0
    } else {
        TIMELINE_GUTTER_WIDTH
    };
    let canvas_width_pct = (zoom * 100.0).clamp(100.0, 400.0);
    let playhead_pct = ((clamped_playhead / safe_dur) * 100.0).clamp(0.0, 100.0);
    let ghost_info = hover_time().map(|ht| {
        let pct = ((ht / safe_dur) * 100.0).clamp(0.0, 100.0);
        (ht, pct)
    });

    let rendered_tracks = live_tracks.read().clone();
    let track_count = rendered_tracks.len();
    let list_height = if track_count == 0 {
        0.0
    } else {
        (track_count as f64) * TIMELINE_ROW_HEIGHT
            + ((track_count - 1) as f64) * TIMELINE_ROW_GAP
    };

    let reorder_preview_y = match active_drag {
        TimelineDrag::ReorderTrack { track_idx, .. } => {
            Some((track_idx as f64) * TIMELINE_ROW_PITCH)
        }
        _ => None,
    };

    let mut ordered_tracks: Vec<(usize, &TimelineTrack)> =
        rendered_tracks.iter().enumerate().collect();
    ordered_tracks.sort_by(|(ia, a), (ib, b)| a.id.cmp(&b.id).then_with(|| ia.cmp(ib)));

    rsx! {
        if is_dragging {
            div {
                style: "position:fixed;inset:0;z-index:9999;cursor:{shield_cursor};user-select:none;touch-action:none;",
                onmousemove: move |evt| {
                    if evt.data().held_buttons().is_empty() {
                        end_timeline_drag(drag, seg_preview);
                        return;
                    }
                    let coords = evt.data().client_coordinates();
                    apply_timeline_pointer(
                        coords.x,
                        coords.y,
                        drag,
                        seg_preview,
                        swap_glide_seg,
                        swap_glide_seq,
                        lane_bounds(),
                        tracks_bounds(),
                        live_tracks,
                        live_work_area,
                        safe_dur,
                        snap_fps,
                        hover_time,
                        on_scrub,
                        on_trim_segment,
                        on_move_segments,
                        on_change_keyframes,
                        on_work_area_change,
                        on_reorder_track,
                    );
                },
                onmouseup: move |_| end_timeline_drag(drag, seg_preview),
            }
        }

        div {
            class: "cw-card cw-timeline",
            style: "--cw-tl-gutter-w:{gutter_px:.0}px;",
            ontouchmove: move |evt| {
                if is_dragging {
                    if let Some(t) = evt.data().touches().first() {
                        let coords = t.client_coordinates();
                        apply_timeline_pointer(
                            coords.x,
                            coords.y,
                            drag,
                            seg_preview,
                            swap_glide_seg,
                            swap_glide_seq,
                            lane_bounds(),
                            tracks_bounds(),
                            live_tracks,
                            live_work_area,
                            safe_dur,
                            snap_fps,
                            hover_time,
                            on_scrub,
                            on_trim_segment,
                            on_move_segments,
                            on_change_keyframes,
                            on_work_area_change,
                            on_reorder_track,
                        );
                    }
                }
            },
            ontouchend: move |_| {
                if is_dragging {
                    end_timeline_drag(drag, seg_preview);
                }
            },
            ontouchcancel: move |_| {
                if is_dragging {
                    end_timeline_drag(drag, seg_preview);
                }
            },
            div {
                class: "cw-tl-header",
                div {
                    class: "cw-row-wrap",
                    if !tabs.is_empty() {
                        SegmentedControl {
                            options: tabs,
                            value: active_tab,
                            on_change: move |next| {
                                if let Some(cb) = &on_tab_change {
                                    cb.call(next);
                                }
                            },
                        }
                    }
                }

                div {
                    class: "cw-row",
                    style: "gap:6px;",
                    IconButton {
                        size: ControlSize::Sm,
                        variant: ButtonVariant::Subtle,
                        label: "Jump to start".to_string(),
                        icon: IconName::SkipBack,
                        onclick: move |_| {
                            let start_t = live_work_area().map(|(i, _)| i).unwrap_or(0.0);
                            on_scrub.call(start_t);
                        },
                    }
                    if let Some(play_cb) = &on_toggle_play {
                        {
                            let handler = *play_cb;
                            rsx! {
                                IconButton {
                                    size: ControlSize::Sm,
                                    variant: ButtonVariant::Accent,
                                    label: if playing { "Pause timeline".to_string() } else { "Play timeline".to_string() },
                                    icon: if playing { IconName::Pause } else { IconName::Play },
                                    onclick: move |_| handler.call(!playing),
                                }
                            }
                        }
                    }
                    IconButton {
                        size: ControlSize::Sm,
                        variant: ButtonVariant::Subtle,
                        label: "Jump to end".to_string(),
                        icon: IconName::SkipForward,
                        onclick: move |_| {
                            let end_t = live_work_area().map(|(_, o)| o).unwrap_or(safe_dur);
                            on_scrub.call(end_t);
                        },
                    }
                    div {
                        class: "cw-mono cw-text-xs",
                        style: "padding:4px 10px;border-radius:10px;background:var(--cw-bg-input);border:1px solid var(--cw-border);",
                        span { class: "cw-text-fg", style: "font-weight:700;", "{format_timecode_tenths(clamped_playhead)}" }
                        span { class: "cw-text-subtle", " / {format_timecode_tenths(safe_dur)}" }
                    }
                    if let Some(fps) = snap_fps {
                        span {
                            class: "cw-mono cw-text-subtle",
                            style: "font-size:11px;padding:3px 7px;border-radius:8px;background:var(--cw-bg-subtle);border:1px solid var(--cw-border);",
                            "{fps} fps"
                        }
                    }
                }

                if let Some(actions) = header_actions {
                    div { class: "cw-row-wrap", {actions} }
                }
            }

            div {
                class: "cw-tl-scroll",
                onscroll: move |_| {
                    spawn(async move {
                        if let Some(el) = ruler_el() {
                            if let Ok(r) = el.get_client_rect().await {
                                lane_bounds.set(Some((r.origin.x, r.size.width)));
                            }
                        }
                    });
                },
                div {
                    class: "cw-tl-body",
                    style: "width:{canvas_width_pct:.1}%;",
                    onmouseenter: move |_| {
                        spawn(async move {
                            if let Some(el) = ruler_el() {
                                if let Ok(r) = el.get_client_rect().await {
                                    lane_bounds.set(Some((r.origin.x, r.size.width)));
                                }
                            }
                            if let Some(el) = tracks_el() {
                                if let Ok(r) = el.get_client_rect().await {
                                    tracks_bounds.set(Some((r.origin.y, r.size.height)));
                                }
                            }
                        });
                    },
                    onmousemove: move |evt| {
                        if let Some((ox, w)) = lane_bounds() {
                            let cx = evt.data().client_coordinates().x;
                            if cx >= ox && cx <= ox + w {
                                let raw_t = time_from_pointer_x(cx, ox, w, safe_dur);
                                hover_time.set(Some(snap_timeline_time(raw_t, snap_fps, safe_dur)));
                            } else {
                                hover_time.set(None);
                            }
                        }
                    },
                    onmouseleave: move |_| {
                        if matches!(drag(), TimelineDrag::Idle) {
                            hover_time.set(None);
                        }
                    },

                    {render_timeline_ruler_row(
                        add_track_slot,
                        safe_dur,
                        snap_fps,
                        ticks,
                        live_work_area(),
                        drag,
                        ruler_el,
                        lane_bounds,
                        on_scrub,
                    )}

                    div {
                        class: "cw-tl-tracks-list",
                        style: "height:{list_height:.1}px;",
                        onmounted: move |evt| {
                            let rc = evt.data();
                            tracks_el.set(Some(rc.clone()));
                            spawn(async move {
                                if let Ok(r) = rc.get_client_rect().await {
                                    tracks_bounds.set(Some((r.origin.y, r.size.height)));
                                }
                            });
                        },
                        if let Some(py) = reorder_preview_y {
                            div {
                                aria_hidden: "true",
                                class: "cw-tl-row-preview",
                                style: "transform:translateY({py:.1}px);",
                            }
                        }
                        for (track_idx, track) in ordered_tracks {
                            {
                                let (row_y, is_row_dragging) = match active_drag {
                                    TimelineDrag::ReorderTrack {
                                        track_idx: ti,
                                        drag_y,
                                        ..
                                    } if ti == track_idx => (drag_y, true),
                                    _ => ((track_idx as f64) * TIMELINE_ROW_PITCH, false),
                                };
                                render_timeline_track_row(
                                    track_idx,
                                    track_count,
                                    row_y,
                                    is_row_dragging,
                                    track,
                                    safe_dur,
                                    snap_fps,
                                    clamped_playhead,
                                    playing,
                                    drag,
                                    seg_preview,
                                    swap_glide_seg,
                                    live_tracks,
                                    kf_seq,
                                    ruler_el,
                                    lane_bounds,
                                    tracks_el,
                                    tracks_bounds,
                                    on_scrub,
                                    on_select_segment,
                                    on_change_keyframes,
                                    on_toggle_track_state,
                                    show_track_toggles,
                                    allow_keyframe_edit,
                                    allow_segment_trim,
                                    allow_segment_move,
                                    allow_track_reorder,
                                    on_remove_track,
                                    on_empty_track_action,
                                )
                            }
                        }
                    }

                    div {
                        aria_hidden: "true",
                        class: "cw-tl-playhead-layer",
                        if let Some((ht, g_pct)) = ghost_info {
                            div {
                                style: "position:absolute;top:18px;bottom:0;left:{g_pct:.3}%;width:1px;\
                                        background:var(--cw-border-strong);border-left:1px dashed var(--cw-text-muted);opacity:0.75;",
                                span {
                                    class: "cw-flyout cw-mono",
                                    style: "position:absolute;top:-22px;left:0;transform:translateX(-50%);padding:1px 6px;\
                                            border-radius:6px;font-size:10px;font-weight:700;white-space:nowrap;",
                                    "{format_timecode_tenths(ht)}"
                                }
                            }
                        }

                        div {
                            style: "position:absolute;top:18px;bottom:0;left:{playhead_pct:.3}%;width:2px;\
                                    transform:translateX(-1px);background:var(--cw-accent-primary);\
                                    box-shadow:0 0 10px var(--cw-accent-glow);",
                            span {
                                "data-playing": "{playing}",
                                class: "cw-tl-playhead-cap",
                                onmousedown: move |evt| {
                                    evt.stop_propagation();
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
                            }
                        }
                    }
                }
            }
        }
    }
}
