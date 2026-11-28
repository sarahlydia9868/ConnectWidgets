use connect_widgets::{
    active_subtitle_at_time, build_eq_curve_svg_paths, build_keyframe_curve_svg_path,
    clamp_trimmed_segment, clamp_trimmed_segment_bounded, clamp_work_area_edge,
    embedded_stylesheet, evaluate_eq_response_db, evaluate_keyframe_curve,
    find_nearest_marker_index, format_smpte_timecode, format_timecode, format_timecode_tenths,
    format_webvtt_cue_block, move_and_swap_segment, move_and_swap_segment_with_preview,
    move_keyframe_time, norm_to_freq_hz, snap_timeline_time, step_marker_time,
    target_track_index_from_y, time_from_pointer_x, toggle_keyframe_at_time, track_color_rgb,
    ConnectThemeProvider, CurveKeyframe, EqBand, EqBandKind, IconName, KeyframeCurveEditor,
    KeyframeEasing, ParametricEqGraph, SpectrumBars, StudioTimeline, SubtitleCue,
    SubtitleCueEditor, TabOption, TimelineKeyframe, TimelineLeading, TimelineMarker,
    TimelineMarkerBar, TimelineSegment, TimelineTrack, TransportControlBar, TrimEdge, WorkAreaEdge,
};
use dioxus::prelude::*;

#[test]
fn computes_timecode_scrub_fps_snap_and_keyframes() {
    assert_eq!(format_timecode(0.0), "0:00");
    assert_eq!(format_timecode(65.9), "1:05");
    assert_eq!(format_timecode_tenths(12.36), "0:12.4");
    assert_eq!(track_color_rgb("#3b82f6"), "59, 130, 246");

    let scrubbed = time_from_pointer_x(300.0, 100.0, 400.0, 12.0);
    assert!((scrubbed - 6.0).abs() < 1e-6);

    // FPS grid snapping (24 fps => 1/24 = 0.0416667s steps)
    let snapped_24 = snap_timeline_time(1.018, Some(24), 12.0);
    assert!((snapped_24 - (24.0 / 24.0)).abs() < 1e-6);
    let snapped_half = snap_timeline_time(0.51, Some(10), 12.0);
    assert!((snapped_half - 0.5).abs() < 1e-6);

    // Work area edge clamping with FPS snap
    let (w_in, w_out) =
        clamp_work_area_edge(1.0, 8.0, WorkAreaEdge::In, 7.9, Some(10), 12.0, 0.5);
    assert!((w_in - 7.5).abs() < 1e-6);
    assert!((w_out - 8.0).abs() < 1e-6);

    // Keyframe retime, sort, and toggle insertion/removal
    let kfs = vec![
        TimelineKeyframe::new("k0", 1.0),
        TimelineKeyframe::new("k1", 4.0).with_easing(KeyframeEasing::Ease),
    ];
    let (moved_kfs, new_idx) = move_keyframe_time(&kfs, 0, 6.02, Some(10), 12.0);
    assert_eq!(new_idx, 1);
    assert_eq!(moved_kfs[1].id, "k0");
    assert!((moved_kfs[1].time - 6.0).abs() < 1e-6);

    let inserted = toggle_keyframe_at_time(
        &kfs,
        2.5,
        Some(10),
        12.0,
        0.12,
        "k2",
        KeyframeEasing::Hold,
    );
    assert_eq!(inserted.len(), 3);
    assert_eq!(inserted[1].id, "k2");
    assert_eq!(inserted[1].easing.cycle_next(), KeyframeEasing::Linear);

    let removed = toggle_keyframe_at_time(
        &inserted,
        2.52,
        Some(10),
        12.0,
        0.12,
        "k3",
        KeyframeEasing::Linear,
    );
    assert_eq!(removed.len(), 2);

    let (s1, e1) = clamp_trimmed_segment(2.0, 8.0, TrimEdge::Start, 9.5, 12.0, 0.5);
    assert!((s1 - 7.5).abs() < 1e-6);
    assert!((e1 - 8.0).abs() < 1e-6);

    let (s2, e2) = clamp_trimmed_segment_bounded(2.0, 8.0, TrimEdge::End, 11.0, 1.0, 9.2, 0.5);
    assert!((s2 - 2.0).abs() < 1e-6);
    assert!((e2 - 9.2).abs() < 1e-6);
}

#[test]
fn emits_dashed_swap_preview_before_threshold_and_swaps_past_neighbor() {
    let base = vec![
        TimelineSegment::new("a", 0.6, 5.4, "Title Overlay"),
        TimelineSegment::new("b", 6.4, 11.2, "Key Callout"),
    ];

    let free = move_and_swap_segment_with_preview(&base, 0, 3.6, 2.4, 12.0);
    assert!(!free.swapped);
    assert!(free.preview.is_none());

    let midway = move_and_swap_segment_with_preview(&base, 0, 7.2, 2.4, 12.0);
    assert_eq!(midway.active_index, 0);
    assert!(!midway.swapped);
    let preview = midway.preview.expect("expected dashed swap preview box");
    assert_eq!(preview.label, "Title Overlay");
    assert_eq!(preview.target_seg_id, "b");
    assert!((preview.start - 6.4).abs() < 1e-6);
    assert!((preview.end - 11.2).abs() < 1e-6);

    let full = move_and_swap_segment_with_preview(&base, 0, 10.6, 2.4, 12.0);
    assert_eq!(full.active_index, 1);
    assert!(full.swapped);
    assert!(full.preview.is_none());
    assert_eq!(full.segments[0].id, "b");
    assert_eq!(full.segments[1].id, "a");

    let (swapped_back, idx3) = move_and_swap_segment(&full.segments, 1, 1.8, 2.4, 12.0);
    assert_eq!(idx3, 0);
    assert_eq!(swapped_back[0].id, "a");

    assert_eq!(target_track_index_from_y(115.0, 100.0, 200.0, 4, 0), 0);
    assert_eq!(target_track_index_from_y(175.0, 100.0, 200.0, 4, 0), 1);
}

#[component]
fn StudioTimelineProbe() -> Element {
    rsx! {
        ConnectThemeProvider {
            StudioTimeline {
                duration: 12.0,
                playhead: 3.4,
                playing: true,
                snap_fps: Some(24),
                work_area: Some((1.0, 10.0)),
                show_track_toggles: true,
                on_scrub: move |_| {},
                tabs: vec![
                    TabOption::new("all", "All Layers"),
                    TabOption::new("video", "Video & Zoom"),
                ],
                active_tab: "all".to_string(),
                tracks: vec![
                    TimelineTrack::new("video", "Video", "#3b82f6")
                        .with_segments(vec![
                            TimelineSegment::new("c1", 0.0, 6.0, "Main Clip")
                                .with_detail("6.0s")
                                .with_selected(true),
                        ]),
                    TimelineTrack::new("motion", "Transform", "#f59e0b")
                        .with_keyframes(vec![
                            TimelineKeyframe::new("k0", 1.0).with_easing(KeyframeEasing::Linear),
                            TimelineKeyframe::new("k1", 5.0).with_easing(KeyframeEasing::Ease),
                            TimelineKeyframe::new("k2", 9.0).with_easing(KeyframeEasing::Hold),
                        ]),
                    TimelineTrack::new("thumb", "Preview Art", "#10b981")
                        .with_image("data:image/svg+xml;utf8,<svg xmlns='http://www.w3.org/2000/svg'/>"),
                    TimelineTrack::new("zoom", "Zoom", "#a855f7")
                        .with_icon(IconName::Search)
                        .locked(true)
                        .removable(true)
                        .with_empty_cta("No zoom keyframes", "Generate"),
                ],
                on_remove_track: Some(EventHandler::new(move |_| {})),
            }
        }
    }
}

#[component]
fn LockedTimelineProbe() -> Element {
    rsx! {
        ConnectThemeProvider {
            StudioTimeline {
                duration: 10.0,
                playhead: 1.0,
                allow_track_reorder: false,
                allow_segment_move: false,
                allow_segment_trim: false,
                on_scrub: move |_| {},
                tracks: vec![
                    TimelineTrack::new("t1", "Track One", "#3b82f6")
                        .with_segments(vec![TimelineSegment::new("s1", 1.0, 4.0, "Static Clip")]),
                    TimelineTrack::new("t2", "Track Two", "#14b8a6"),
                ],
            }
            KeyframeCurveEditor {
                label: "Opacity Curve".to_string(),
                unit: "%".to_string(),
                duration_secs: 8.0,
                playhead_time: 2.0,
                keyframes: vec![
                    CurveKeyframe::new("k0", 0.0, 0.0).with_easing(KeyframeEasing::Linear),
                    CurveKeyframe::new("k1", 4.0, 100.0).with_easing(KeyframeEasing::Hold),
                    CurveKeyframe::new("k2", 8.0, 40.0).with_easing(KeyframeEasing::Ease),
                ],
            }
            TransportControlBar {
                current_time: 65.5,
                duration_secs: 120.0,
                fps: 24,
            }
            ParametricEqGraph {
                bands: vec![EqBand::new("b1", EqBandKind::Peaking, 0.5, 6.0)],
            }
            SpectrumBars {
                magnitudes: vec![0.2, 0.6, 0.9],
            }
            TimelineMarkerBar {
                markers: vec![TimelineMarker::new("m1", 2.0, "Intro", "#38bdf8")],
                duration_secs: 10.0,
                current_time: 2.0,
            }
            SubtitleCueEditor {
                cues: vec![SubtitleCue::new("c1", 1.0, 4.0, "Host", "Hello Studio")],
                current_time: 2.0,
            }
        }
    }
}

#[test]
fn renders_studio_timeline_keyframes_work_area_and_track_states() {
    let default_track = TimelineTrack::new("plain", "Plain", "#3b82f6");
    assert_eq!(default_track.leading, TimelineLeading::None);

    let mut vdom = VirtualDom::new(StudioTimelineProbe);
    vdom.rebuild_in_place();
    let html = dioxus_ssr::render(&vdom);
    assert!(html.contains("All Layers"));
    assert!(html.contains("24 fps"));
    assert!(html.contains("cw-tl-work-area"));
    assert!(html.contains("cw-tl-keyframe"));
    assert!(html.contains("data-easing=\"ease\""));
    assert!(html.contains("data-easing=\"hold\""));
    assert!(html.contains("cw-tl-state-btn"));
    assert!(html.contains("data-locked=\"true\""));
    assert!(html.contains("cw-tl-leading-img"));
    assert!(!html.contains("cw-tl-grip"));

    let mut locked_vdom = VirtualDom::new(LockedTimelineProbe);
    locked_vdom.rebuild_in_place();
    let locked_html = dioxus_ssr::render(&locked_vdom);
    assert!(locked_html.contains("data-draggable=\"false\""));
    assert!(locked_html.contains("data-movable=\"false\""));
    assert!(!locked_html.contains("Trim segment start"));
    assert!(locked_html.contains("Opacity Curve"));
    assert!(locked_html.contains("t=2.00s · 50.0%"));

    let curve_kfs = vec![
        CurveKeyframe::new("c0", 0.0, 10.0).with_easing(KeyframeEasing::Linear),
        CurveKeyframe::new("c1", 4.0, 90.0).with_easing(KeyframeEasing::Hold),
        CurveKeyframe::new("c2", 8.0, 20.0),
    ];
    assert!((evaluate_keyframe_curve(&curve_kfs, 2.0) - 50.0).abs() < 1e-6);
    assert!((evaluate_keyframe_curve(&curve_kfs, 6.0) - 90.0).abs() < 1e-6);
    let (stroke_d, area_d) = build_keyframe_curve_svg_path(&curve_kfs, 8.0, (0.0, 100.0), (560.0, 168.0));
    assert!(stroke_d.starts_with("M "));
    assert!(area_d.ends_with(" Z"));
    assert_eq!(format_smpte_timecode(65.5, 24), "00:01:05:12");
    assert!((norm_to_freq_hz(0.0) - 20.0).abs() < 1e-6);
    assert!((norm_to_freq_hz(1.0) - 20_000.0).abs() < 1e-3);
    let eq_bands = vec![EqBand::new("b1", EqBandKind::Peaking, 0.5, 8.0)];
    assert!((evaluate_eq_response_db(&eq_bands, 0.5) - 8.0).abs() < 1e-6);
    let (eq_stroke, eq_area) = build_eq_curve_svg_paths(&eq_bands, (540.0, 160.0));
    assert!(eq_stroke.starts_with("M "));
    assert!(eq_area.ends_with(" Z"));
    assert!(locked_html.contains("00:01:05:12"));
    assert!(locked_html.contains("Parametric Equalizer"));
    assert!(locked_html.contains("Audio frequency spectrum analyzer"));
    assert!(locked_html.contains("Chapter &amp; Cue Markers") || locked_html.contains("Chapter & Cue Markers"));
    assert!(locked_html.contains("Host: Hello Studio"));

    let mks = vec![
        TimelineMarker::new("m1", 1.5, "One", "#38bdf8"),
        TimelineMarker::new("m2", 6.0, "Two", "#10b981"),
    ];
    assert_eq!(find_nearest_marker_index(&mks, 5.2), Some(1));
    assert_eq!(step_marker_time(&mks, 2.0, true), Some(6.0));
    assert_eq!(step_marker_time(&mks, 2.0, false), Some(1.5));
    let cues = vec![SubtitleCue::new("c1", 1.0, 3.5, "Narrator", "Cue line")];
    assert!(active_subtitle_at_time(&cues, 2.0).is_some());
    assert!(format_webvtt_cue_block(0, &cues[0]).contains("00:00:01.000 --> 00:00:03.500"));

    let css = embedded_stylesheet();
    assert!(css.contains(".cw-tl-seg-preview"));
    assert!(css.contains(".cw-tl-keyframe"));
    assert!(css.contains(".cw-tl-work-area"));
}
