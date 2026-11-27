use connect_widgets::{
    BadgeSeverity, Button, ButtonVariant, ControlSize, DropDownButton, IconName, InfoBadge,
    MenuActionItem, StudioTimeline, TabOption, TimelineSegment, TimelineTrack,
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
    removable: bool,
    clips: Vec<DemoClip>,
    empty_prompt: Option<String>,
    empty_action: Option<String>,
}

#[component]
pub fn StudioTimelineSampleCard() -> Element {
    let duration = 12.0_f64;
    let mut playhead = use_signal(|| 3.4_f64);
    let mut playing = use_signal(|| false);
    let mut active_tab = use_signal(|| "all".to_string());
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
                empty_prompt: None,
                empty_action: None,
            },
            DemoTrack {
                id: "text".into(),
                label: "Captions".into(),
                icon: IconName::Type,
                color_hex: "#14b8a6".into(),
                category: TrackCategory::OverlaysAudio,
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
                empty_prompt: None,
                empty_action: None,
            },
            DemoTrack {
                id: "audio".into(),
                label: "Voiceover".into(),
                icon: IconName::Volume,
                color_hex: "#10b981".into(),
                category: TrackCategory::OverlaysAudio,
                removable: true,
                clips: vec![DemoClip {
                    id: "a-0".into(),
                    start: 0.4,
                    end: 10.8,
                    label: "Studio Mic".into(),
                    detail_suffix: None,
                }],
                empty_prompt: None,
                empty_action: None,
            },
            DemoTrack {
                id: "zoom".into(),
                label: "Zoom".into(),
                icon: IconName::Search,
                color_hex: "#a855f7".into(),
                category: TrackCategory::VideoMotion,
                removable: true,
                clips: vec![DemoClip {
                    id: "z-0".into(),
                    start: 2.0,
                    end: 6.2,
                    label: "Auto Zoom".into(),
                    detail_suffix: Some("1.5x".into()),
                }],
                empty_prompt: Some("No zoom keyframes in lane.".into()),
                empty_action: Some("Generate".into()),
            },
        ]
    });

    let tab_val = active_tab();
    let current_sel = selected_clip();
    let all_tracks = tracks.read().clone();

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

            let mut item = TimelineTrack::new(
                tr.id.clone(),
                tr.label.clone(),
                tr.icon,
                tr.color_hex.clone(),
            )
            .with_segments(segs)
            .removable(tr.removable);

            if let (Some(prompt), Some(act)) = (&tr.empty_prompt, &tr.empty_action) {
                item = item.with_empty_cta(prompt.clone(), act.clone());
            }
            item
        })
        .collect();

    let status_badge = match &current_sel {
        Some((tid, sidx)) => format!("Selected: {tid}[{sidx}]"),
        None => "Click or drag any clip".to_string(),
    };

    rsx! {
        ControlSampleCard {
            full_span: true,
            title: "StudioTimeline (Interactive Multi-Track Editor)".to_string(),
            description: "Drag left track headers up/down to reorder tracks, drag clips left/right (pushing cleanly without overlap and swapping order when dragged all the way across a neighbor), hover edges to trim, or press Play.".to_string(),
            code: "StudioTimeline {\n    duration: 12.0,\n    playhead: playhead(),\n    playing: playing(),\n    on_scrub: move |t| playhead.set(t),\n    tracks: tracks,\n    on_move_segments: Some(EventHandler::new(move_segs)),\n    on_reorder_track: Some(EventHandler::new(reorder_tracks)),\n    on_trim_segment: Some(EventHandler::new(trim_seg)),\n}".to_string(),
            StudioTimeline {
                duration: duration,
                playhead: playhead(),
                on_scrub: move |t| playhead.set(t),
                playing: playing(),
                on_toggle_play: Some(EventHandler::new(move |next| playing.set(next))),
                tabs: vec![
                    TabOption::new("all", "All Layers").with_icon(IconName::Layers),
                    TabOption::new("video", "Video & Zoom").with_icon(IconName::Film),
                    TabOption::new("overlays", "Captions & Audio").with_icon(IconName::Volume),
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
                            MenuActionItem::new("Captions", "Captions Track").with_icon(IconName::Type),
                            MenuActionItem::new("Audio", "Audio FX Track").with_icon(IconName::Volume),
                            MenuActionItem::new("Highlight", "Zoom Keyframes").with_icon(IconName::Sparkles),
                        ],
                        on_select_item: move |kind: String| {
                            let n = next_extra_id();
                            next_extra_id.set(n + 1);
                            let id = format!("layer-{n}");
                            let (icon, hex, cat, clips, prompt, act) = match kind.as_str() {
                                "Audio" => (
                                    IconName::Volume,
                                    "#22c55e",
                                    TrackCategory::OverlaysAudio,
                                    vec![DemoClip {
                                        id: format!("c-{n}"),
                                        start: 1.5,
                                        end: 8.5,
                                        label: "Ambient Bed".into(),
                                        detail_suffix: None,
                                    }],
                                    None,
                                    None,
                                ),
                                "Highlight" => (
                                    IconName::Sparkles,
                                    "#ec4899",
                                    TrackCategory::VideoMotion,
                                    Vec::new(),
                                    Some("No keyframes yet — click Generate.".into()),
                                    Some("Generate".into()),
                                ),
                                _ => (
                                    IconName::Type,
                                    "#0ea5e9",
                                    TrackCategory::OverlaysAudio,
                                    vec![DemoClip {
                                        id: format!("c-{n}"),
                                        start: 2.0,
                                        end: 9.0,
                                        label: format!("Overlay #{n}"),
                                        detail_suffix: None,
                                    }],
                                    None,
                                    None,
                                ),
                            };
                            active_tab.set("all".to_string());
                            tracks.write().push(DemoTrack {
                                id,
                                label: kind,
                                icon,
                                color_hex: hex.into(),
                                category: cat,
                                removable: true,
                                clips,
                                empty_prompt: prompt,
                                empty_action: act,
                            });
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
                        "Split at Playhead"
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
                on_reorder_track: Some(EventHandler::new(move |(from_v, to_v): (usize, usize)| {
                    let Some(from_id) = reorder_ids.get(from_v) else {
                        return;
                    };
                    let Some(to_id) = reorder_ids.get(to_v) else {
                        return;
                    };
                    let mut list = tracks.write();
                    let Some(src_pos) = list.iter().position(|t| &t.id == from_id) else {
                        return;
                    };
                    let Some(dst_pos) = list.iter().position(|t| &t.id == to_id) else {
                        return;
                    };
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
                on_empty_track_action: Some(EventHandler::new(move |tid: String| {
                    if let Some(tr) = tracks.write().iter_mut().find(|x| x.id == tid) {
                        tr.clips = vec![
                            DemoClip {
                                id: format!("{tid}-g1"),
                                start: 1.4,
                                end: 4.8,
                                label: "Auto Focus".into(),
                                detail_suffix: Some("1.4x".into()),
                            },
                            DemoClip {
                                id: format!("{tid}-g2"),
                                start: 6.6,
                                end: 10.4,
                                label: "Detail Zoom".into(),
                                detail_suffix: Some("1.6x".into()),
                            },
                        ];
                    }
                })),
            }
        }
    }
}
