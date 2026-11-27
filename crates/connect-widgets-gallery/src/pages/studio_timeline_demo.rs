use connect_widgets::{
    BadgeSeverity, Button, ButtonVariant, ControlSize, DropDownButton, IconName, InfoBadge,
    KeyframeEasing, MenuActionItem, SegmentedControl, StudioTimeline, TabOption, TimelineKeyframe,
    TimelineLeading, TimelineSegment, TimelineTrack, ToggleSwitch,
};
use dioxus::prelude::*;

use crate::sample_card::ControlSampleCard;

#[derive(Clone, Copy, PartialEq, Eq)]
enum TrackCategory {
    VideoMotion,
    OverlaysAudio,
}

#[derive(Clone)]
struct DemoClip {
    id: String,
    start: f64,
    end: f64,
    label: String,
    detail_suffix: Option<String>,
}

#[derive(Clone)]
struct DemoTrack {
    id: String,
    label: String,
    icon: IconName,
    color_hex: String,
    category: TrackCategory,
    visible: bool,
    locked: bool,
    removable: bool,
    clips: Vec<DemoClip>,
    keyframes: Vec<TimelineKeyframe>,
    empty_prompt: Option<String>,
    empty_action: Option<String>,
}

fn demo_thumbnail_uri(hex: &str, glyph: &str) -> String {
    let encoded_hex = hex.replace('#', "%23");
    format!(
        "data:image/svg+xml;utf8,\
        <svg xmlns='http://www.w3.org/2000/svg' width='44' height='44' viewBox='0 0 44 44'>\
        <defs><linearGradient id='g' x1='0' y1='0' x2='1' y2='1'>\
        <stop offset='0%' stop-color='{encoded_hex}'/>\
        <stop offset='100%' stop-color='%230f172a'/>\
        </linearGradient></defs>\
        <rect width='44' height='44' rx='10' fill='url(%23g)'/>\
        <circle cx='34' cy='10' r='8' fill='white' fill-opacity='0.18'/>\
        <text x='22' y='28' text-anchor='middle' font-family='sans-serif' font-size='16' font-weight='700' fill='white'>{glyph}</text>\
        </svg>"
    )
}

#[component]
pub fn StudioTimelineSampleCard() -> Element {
    let duration = 12.0_f64;
    let mut playhead = use_signal(|| 3.4_f64);
    let mut playing = use_signal(|| false);
    let mut active_tab = use_signal(|| "all".to_string());
    let mut leading_mode = use_signal(|| "none".to_string());
    let mut fps_mode = use_signal(|| "off".to_string());
    let mut zoom_mode = use_signal(|| "1x".to_string());
    let mut use_work_area = use_signal(|| true);
    let mut work_area = use_signal(|| (1.0_f64, 10.5_f64));
    let mut show_track_toggles = use_signal(|| true);
    let mut allow_track_reorder = use_signal(|| true);
    let mut allow_segment_move = use_signal(|| true);
    let mut allow_segment_trim = use_signal(|| true);
    let mut selected_clip: Signal<Option<(String, usize)>> =
        use_signal(|| Some(("text".to_string(), 0)));
    let mut next_extra_id = use_signal(|| 1_u32);

    let mut tracks = use_signal(|| {
        vec![
            DemoTrack {
                id: "video".into(),
                label: "Video".into(),
                icon: IconName::Film,
                color_hex: "#3b82f6".into(),
                category: TrackCategory::VideoMotion,
                visible: true,
                locked: false,
                removable: false,
                clips: vec![
                    DemoClip {
                        id: "v-0".into(),
                        start: 0.0,
                        end: 5.2,
                        label: "Intro Shot".into(),
                        detail_suffix: None,
                    },
                    DemoClip {
                        id: "v-1".into(),
                        start: 5.8,
                        end: 11.6,
                        label: "Main Capture".into(),
                        detail_suffix: None,
                    },
                ],
                keyframes: Vec::new(),
                empty_prompt: None,
                empty_action: None,
            },
            DemoTrack {
                id: "transform".into(),
                label: "Transform".into(),
                icon: IconName::Diamond,
                color_hex: "#f59e0b".into(),
                category: TrackCategory::VideoMotion,
                visible: true,
                locked: false,
                removable: true,
                clips: Vec::new(),
                keyframes: vec![
                    TimelineKeyframe::new("kf-0", 0.8)
                        .with_easing(KeyframeEasing::Linear)
                        .with_label("Origin"),
                    TimelineKeyframe::new("kf-1", 4.2)
                        .with_easing(KeyframeEasing::Ease)
                        .with_label("Scale Peak")
                        .with_selected(true),
                    TimelineKeyframe::new("kf-2", 7.6)
                        .with_easing(KeyframeEasing::Hold)
                        .with_label("Hold Pose"),
                    TimelineKeyframe::new("kf-3", 10.4)
                        .with_easing(KeyframeEasing::Ease)
                        .with_label("Settle"),
                ],
                empty_prompt: None,
                empty_action: None,
            },
            DemoTrack {
                id: "text".into(),
                label: "Captions".into(),
                icon: IconName::Type,
                color_hex: "#14b8a6".into(),
                category: TrackCategory::OverlaysAudio,
                visible: true,
                locked: false,
                removable: true,
                clips: vec![
                    DemoClip {
                        id: "t-0".into(),
                        start: 0.6,
                        end: 5.2,
                        label: "Title Overlay".into(),
                        detail_suffix: None,
                    },
                    DemoClip {
                        id: "t-1".into(),
                        start: 6.4,
                        end: 11.2,
                        label: "Key Callout".into(),
                        detail_suffix: None,
                    },
                ],
                keyframes: Vec::new(),
                empty_prompt: None,
                empty_action: None,
            },
            DemoTrack {
                id: "audio".into(),
                label: "Voiceover".into(),
                icon: IconName::Volume,
                color_hex: "#10b981".into(),
                category: TrackCategory::OverlaysAudio,
                visible: true,
                locked: false,
                removable: true,
                clips: vec![DemoClip {
                    id: "a-0".into(),
                    start: 0.4,
                    end: 10.8,
                    label: "Studio Mic".into(),
                    detail_suffix: None,
                }],
                keyframes: Vec::new(),
                empty_prompt: None,
                empty_action: None,
            },
        ]
    });

    let tab_val = active_tab();
    let media_val = leading_mode();
    let fps_val = fps_mode();
    let zoom_val = zoom_mode();
    let current_sel = selected_clip();
    let all_tracks = tracks.read().clone();

    let snap_fps = match fps_val.as_str() {
        "24" => Some(24),
        "30" => Some(30),
        "60" => Some(60),
        _ => None,
    };
    let zoom_level = match zoom_val.as_str() {
        "1.5x" => 1.5,
        "2x" => 2.0,
        _ => 1.0,
    };

    let visible_source: Vec<DemoTrack> = all_tracks
        .into_iter()
        .filter(|tr| match tab_val.as_str() {
            "video" => tr.category == TrackCategory::VideoMotion,
            "overlays" => tr.category == TrackCategory::OverlaysAudio,
            _ => true,
        })
        .collect();

    let select_ids: Vec<String> = visible_source.iter().map(|t| t.id.clone()).collect();
    let trim_ids = select_ids.clone();
    let move_ids = select_ids.clone();
    let kf_ids = select_ids.clone();
    let state_ids = select_ids.clone();
    let reorder_ids = select_ids.clone();

    let ui_tracks: Vec<TimelineTrack> = visible_source
        .iter()
        .map(|tr| {
            let segs: Vec<TimelineSegment> = tr
                .clips
                .iter()
                .enumerate()
                .map(|(idx, c)| {
                    let is_sel = current_sel
                        .as_ref()
                        .is_some_and(|(tid, sidx)| tid == &tr.id && *sidx == idx);
                    let detail = match &c.detail_suffix {
                        Some(suf) => format!("{suf} · {:.1}s", c.end - c.start),
                        None => format!("{:.1}s", c.end - c.start),
                    };
                    TimelineSegment::new(c.id.clone(), c.start, c.end, c.label.clone())
                        .with_detail(detail)
                        .with_selected(is_sel)
                })
                .collect();

            let leading = match media_val.as_str() {
                "icon" => TimelineLeading::Icon(tr.icon),
                "image" => {
                    let initial = tr.label.chars().next().unwrap_or('T').to_string();
                    TimelineLeading::Image(demo_thumbnail_uri(&tr.color_hex, &initial))
                }
                _ => TimelineLeading::None,
            };

            let mut item = TimelineTrack::new(tr.id.clone(), tr.label.clone(), tr.color_hex.clone())
                .with_leading(leading)
                .with_segments(segs)
                .with_keyframes(tr.keyframes.clone())
                .visible(tr.visible)
                .locked(tr.locked)
                .removable(tr.removable);

            if let (Some(prompt), Some(act)) = (&tr.empty_prompt, &tr.empty_action) {
                item = item.with_empty_cta(prompt.clone(), act.clone());
            }
            item
        })
        .collect();

    let status_badge = match &current_sel {
        Some((tid, sidx)) => format!("Selected: {tid}[{sidx}]"),
        None => "Drag clips or keyframes".to_string(),
    };

    rsx! {
        ControlSampleCard {
            full_span: true,
            title: "StudioTimeline (Multi-Track Clips, Keyframes & Loop Range)".to_string(),
            description: "Reusable timeline widget with keyframe markers (drag to retime, double-click marker to cycle Linear/Ease/Hold, double-click keyframe lane to insert/remove), FPS snapping, loop work-area handles, zoom, and visibility/lock states.".to_string(),
            code: "StudioTimeline {\n    duration: 12.0,\n    playhead: playhead(),\n    snap_fps: Some(24),\n    work_area: Some((1.0, 10.5)),\n    show_track_toggles: true,\n    on_scrub: move |t| playhead.set(t),\n    tracks: vec![\n        TimelineTrack::new(\"transform\", \"Transform\", \"#f59e0b\")\n            .with_keyframes(vec![TimelineKeyframe::new(\"k0\", 0.8), TimelineKeyframe::new(\"k1\", 4.2)]),\n    ],\n}".to_string(),
            div {
                class: "cw-stack",
                style: "gap:12px;",
                div {
                    class: "cw-row-between",
                    style: "flex-wrap:wrap;gap:10px;padding:8px 12px;border-radius:14px;background:var(--cw-bg-subtle);border:1px solid var(--cw-border);",
                    div {
                        class: "cw-row-wrap",
                        style: "gap:10px;",
                        span { class: "cw-label-caps", "Leading" }
                        SegmentedControl {
                            options: vec![
                                TabOption::new("none", "None"),
                                TabOption::new("icon", "Icon"),
                                TabOption::new("image", "Image"),
                            ],
                            value: media_val,
                            on_change: move |next| leading_mode.set(next),
                        }
                        span { class: "cw-label-caps", "Snap" }
                        SegmentedControl {
                            options: vec![
                                TabOption::new("off", "Free"),
                                TabOption::new("24", "24fps"),
                                TabOption::new("30", "30fps"),
                                TabOption::new("60", "60fps"),
                            ],
                            value: fps_val,
                            on_change: move |next| fps_mode.set(next),
                        }
                        span { class: "cw-label-caps", "Zoom" }
                        SegmentedControl {
                            options: vec![
                                TabOption::new("1x", "1x"),
                                TabOption::new("1.5x", "1.5x"),
                                TabOption::new("2x", "2x"),
                            ],
                            value: zoom_val,
                            on_change: move |next| zoom_mode.set(next),
                        }
                    }
                    div {
                        class: "cw-row-wrap",
                        style: "gap:12px;",
                        ToggleSwitch {
                            small: true,
                            checked: use_work_area(),
                            on_toggle: move |v| use_work_area.set(v),
                            on_label: Some("Loop Area".into()),
                            off_label: Some("Loop Area".into()),
                            aria_label: Some("Toggle loop work area".into()),
                        }
                        ToggleSwitch {
                            small: true,
                            checked: show_track_toggles(),
                            on_toggle: move |v| show_track_toggles.set(v),
                            on_label: Some("Eye & Lock".into()),
                            off_label: Some("Eye & Lock".into()),
                            aria_label: Some("Toggle track visibility and lock buttons".into()),
                        }
                        ToggleSwitch {
                            small: true,
                            checked: allow_track_reorder(),
                            on_toggle: move |v| {
                                allow_track_reorder.set(v);
                                allow_segment_move.set(v);
                                allow_segment_trim.set(v);
                            },
                            on_label: Some("Interactive Edit".into()),
                            off_label: Some("Read-Only".into()),
                            aria_label: Some("Toggle timeline editing permissions".into()),
                        }
                    }
                }

                StudioTimeline {
                    duration: duration,
                    playhead: playhead(),
                    on_scrub: move |t| playhead.set(t),
                    playing: playing(),
                    snap_fps: snap_fps,
                    work_area: if use_work_area() { Some(work_area()) } else { None },
                    on_work_area_change: Some(EventHandler::new(move |wa| work_area.set(wa))),
                    zoom_level: zoom_level,
                    show_track_toggles: show_track_toggles(),
                    allow_track_reorder: allow_track_reorder(),
                    allow_segment_move: allow_segment_move(),
                    allow_segment_trim: allow_segment_trim(),
                    on_toggle_play: Some(EventHandler::new(move |next| playing.set(next))),
                    tabs: vec![
                        TabOption::new("all", "All Layers"),
                        TabOption::new("video", "Video & Motion"),
                        TabOption::new("overlays", "Captions & Audio"),
                    ],
                    active_tab: tab_val,
                    on_tab_change: Some(EventHandler::new(move |next| active_tab.set(next))),
                    tracks: ui_tracks,
                    add_track_slot: Some(rsx! {
                        DropDownButton {
                            size: ControlSize::Sm,
                            label: "Add Track".to_string(),
                            icon: Some(IconName::Plus),
                            items: vec![
                                MenuActionItem::new("Keyframes", "Keyframe Curve").with_icon(IconName::Diamond),
                                MenuActionItem::new("Captions", "Clip Track").with_icon(IconName::Type),
                            ],
                            on_select_item: move |kind: String| {
                                let n = next_extra_id();
                                next_extra_id.set(n + 1);
                                let id = format!("layer-{n}");
                                active_tab.set("all".to_string());
                                if kind == "Keyframes" {
                                    tracks.write().push(DemoTrack {
                                        id,
                                        label: format!("Opacity #{n}"),
                                        icon: IconName::Diamond,
                                        color_hex: "#ec4899".into(),
                                        category: TrackCategory::VideoMotion,
                                        visible: true,
                                        locked: false,
                                        removable: true,
                                        clips: Vec::new(),
                                        keyframes: vec![
                                            TimelineKeyframe::new(format!("k-{n}-a"), 1.2),
                                            TimelineKeyframe::new(format!("k-{n}-b"), 6.0).with_easing(KeyframeEasing::Ease),
                                            TimelineKeyframe::new(format!("k-{n}-c"), 9.8).with_easing(KeyframeEasing::Hold),
                                        ],
                                        empty_prompt: None,
                                        empty_action: None,
                                    });
                                } else {
                                    tracks.write().push(DemoTrack {
                                        id,
                                        label: format!("Overlay #{n}"),
                                        icon: IconName::Type,
                                        color_hex: "#0ea5e9".into(),
                                        category: TrackCategory::OverlaysAudio,
                                        visible: true,
                                        locked: false,
                                        removable: true,
                                        clips: vec![DemoClip {
                                            id: format!("c-{n}"),
                                            start: 2.0,
                                            end: 8.8,
                                            label: format!("Clip #{n}"),
                                            detail_suffix: None,
                                        }],
                                        keyframes: Vec::new(),
                                        empty_prompt: None,
                                        empty_action: None,
                                    });
                                }
                            },
                        }
                    }),
                    header_actions: Some(rsx! {
                        Button {
                            size: ControlSize::Sm,
                            variant: ButtonVariant::Standard,
                            left_icon: Some(IconName::Scissors),
                            onclick: move |_| {
                                let t = playhead();
                                let target_tid = selected_clip()
                                    .map(|(tid, _)| tid)
                                    .unwrap_or_else(|| "video".to_string());
                                let mut list = tracks.write();
                                if let Some(tr) = list.iter_mut().find(|x| x.id == target_tid) {
                                    if let Some(pos) = tr
                                        .clips
                                        .iter()
                                        .position(|c| t > c.start + 0.45 && t < c.end - 0.45)
                                    {
                                        let orig = tr.clips[pos].clone();
                                        tr.clips[pos].end = t;
                                        let n = next_extra_id();
                                        next_extra_id.set(n + 1);
                                        tr.clips.insert(
                                            pos + 1,
                                            DemoClip {
                                                id: format!("split-{n}"),
                                                start: t,
                                                end: orig.end,
                                                label: format!("{} B", orig.label),
                                                detail_suffix: orig.detail_suffix,
                                            },
                                        );
                                        selected_clip.set(Some((target_tid, pos + 1)));
                                    }
                                }
                            },
                            "Split"
                        }
                        InfoBadge {
                            value: status_badge,
                            severity: BadgeSeverity::Accent,
                        }
                    }),
                    on_select_segment: Some(EventHandler::new(move |(v_idx, s_idx): (usize, usize)| {
                        if let Some(tid) = select_ids.get(v_idx) {
                            selected_clip.set(Some((tid.clone(), s_idx)));
                        }
                    })),
                    on_trim_segment: Some(EventHandler::new(
                        move |(v_idx, s_idx, ns, ne): (usize, usize, f64, f64)| {
                            if let Some(tid) = trim_ids.get(v_idx) {
                                if let Some(tr) = tracks.write().iter_mut().find(|x| &x.id == tid) {
                                    if let Some(clip) = tr.clips.get_mut(s_idx) {
                                        clip.start = ns;
                                        clip.end = ne;
                                    }
                                }
                            }
                        },
                    )),
                    on_move_segments: Some(EventHandler::new(
                        move |(v_idx, updated_segs, new_idx): (usize, Vec<TimelineSegment>, usize)| {
                            if let Some(tid) = move_ids.get(v_idx) {
                                if let Some(tr) = tracks.write().iter_mut().find(|x| &x.id == tid) {
                                    let prev_clips = tr.clips.clone();
                                    tr.clips = updated_segs
                                        .into_iter()
                                        .map(|seg| {
                                            let suffix = prev_clips
                                                .iter()
                                                .find(|c| c.id == seg.id)
                                                .and_then(|c| c.detail_suffix.clone());
                                            DemoClip {
                                                id: seg.id,
                                                start: seg.start,
                                                end: seg.end,
                                                label: seg.label,
                                                detail_suffix: suffix,
                                            }
                                        })
                                        .collect();
                                }
                                selected_clip.set(Some((tid.clone(), new_idx)));
                            }
                        },
                    )),
                    on_change_keyframes: Some(EventHandler::new(
                        move |(v_idx, updated_kfs): (usize, Vec<TimelineKeyframe>)| {
                            if let Some(tid) = kf_ids.get(v_idx) {
                                if let Some(tr) = tracks.write().iter_mut().find(|x| &x.id == tid) {
                                    tr.keyframes = updated_kfs;
                                }
                            }
                        },
                    )),
                    on_toggle_track_state: Some(EventHandler::new(
                        move |(v_idx, vis, locked): (usize, bool, bool)| {
                            if let Some(tid) = state_ids.get(v_idx) {
                                if let Some(tr) = tracks.write().iter_mut().find(|x| &x.id == tid) {
                                    tr.visible = vis;
                                    tr.locked = locked;
                                }
                            }
                        },
                    )),
                    on_reorder_track: Some(EventHandler::new(move |(from_v, to_v): (usize, usize)| {
                        let Some(from_id) = reorder_ids.get(from_v) else { return; };
                        let Some(to_id) = reorder_ids.get(to_v) else { return; };
                        let mut list = tracks.write();
                        let Some(src_pos) = list.iter().position(|t| &t.id == from_id) else { return; };
                        let Some(dst_pos) = list.iter().position(|t| &t.id == to_id) else { return; };
                        if src_pos != dst_pos {
                            let moved = list.remove(src_pos);
                            list.insert(dst_pos, moved);
                        }
                    })),
                    on_remove_track: Some(EventHandler::new(move |tid: String| {
                        tracks.write().retain(|t| t.id != tid);
                        if selected_clip().as_ref().is_some_and(|(s, _)| s == &tid) {
                            selected_clip.set(None);
                        }
                    })),
                }
            }
        }
    }
}
