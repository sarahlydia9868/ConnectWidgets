use connect_widgets::{
    clamp_trimmed_segment, clamp_trimmed_segment_bounded, embedded_stylesheet, format_timecode,
    format_timecode_tenths, move_and_swap_segment, move_and_swap_segment_with_preview,
    target_track_index_from_y, time_from_pointer_x, track_color_rgb, ConnectThemeProvider,
    IconName, StudioTimeline, TabOption, TimelineLeading, TimelineSegment, TimelineTrack, TrimEdge,
};
use dioxus::prelude::*;

#[test]
fn computes_timecode_scrub_and_segment_trim_clamping() {
    assert_eq!(format_timecode(0.0), "0:00");
    assert_eq!(format_timecode(65.9), "1:05");
    assert_eq!(format_timecode_tenths(12.36), "0:12.4");

    assert_eq!(track_color_rgb("#3b82f6"), "59, 130, 246");

    let scrubbed = time_from_pointer_x(300.0, 100.0, 400.0, 12.0);
    assert!((scrubbed - 6.0).abs() < 1e-6);
    assert_eq!(time_from_pointer_x(20.0, 100.0, 400.0, 12.0), 0.0);
    assert_eq!(time_from_pointer_x(900.0, 100.0, 400.0, 12.0), 12.0);

    let (s1, e1) = clamp_trimmed_segment(2.0, 8.0, TrimEdge::Start, 9.5, 12.0, 0.5);
    assert!((s1 - 7.5).abs() < 1e-6);
    assert!((e1 - 8.0).abs() < 1e-6);

    // Bounded trim never crosses neighbor segment at 9.2s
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

    // Moving freely in open gap: no swap and no dashed preview box
    let free = move_and_swap_segment_with_preview(&base, 0, 3.6, 2.4, 12.0);
    assert!(!free.swapped);
    assert!(free.preview.is_none());
    assert!((free.segments[0].start - 1.2).abs() < 1e-6);

    // Pushing right into neighbor before reaching full swap threshold:
    // stops flush against 6.4s with zero overlap AND emits dashed swap-slot preview!
    let midway = move_and_swap_segment_with_preview(&base, 0, 7.2, 2.4, 12.0);
    assert_eq!(midway.active_index, 0);
    assert!(!midway.swapped);
    assert!((midway.segments[0].start - 1.6).abs() < 1e-6);
    assert!((midway.segments[0].end - 6.4).abs() < 1e-6);
    assert!((midway.segments[1].start - 6.4).abs() < 1e-6);
    let preview = midway.preview.expect("expected dashed swap preview box");
    assert_eq!(preview.label, "Title Overlay");
    assert_eq!(preview.target_seg_id, "b");
    assert!((preview.start - 6.4).abs() < 1e-6);
    assert!((preview.end - 11.2).abs() < 1e-6);

    // Dragging all the way past Key Callout swaps order cleanly and clears preview
    let full = move_and_swap_segment_with_preview(&base, 0, 10.6, 2.4, 12.0);
    assert_eq!(full.active_index, 1);
    assert!(full.swapped);
    assert!(full.preview.is_none());
    assert_eq!(full.segments[0].id, "b");
    assert_eq!(full.segments[1].id, "a");
    assert!(full.segments[0].end <= full.segments[1].start + 1e-9);

    // Dragging back partway left also emits leftward dashed swap preview before threshold
    let left_mid = move_and_swap_segment_with_preview(&full.segments, 1, 5.2, 2.4, 12.0);
    assert_eq!(left_mid.active_index, 1);
    assert!(!left_mid.swapped);
    let left_prev = left_mid
        .preview
        .expect("expected leftward dashed swap preview");
    assert_eq!(left_prev.target_seg_id, "b");
    assert!((left_prev.start - 1.6).abs() < 1e-6);
    assert!((left_prev.end - 6.4).abs() < 1e-6);

    // Dragging all the way left swaps them back
    let (swapped_back, idx3) = move_and_swap_segment(&full.segments, 1, 1.8, 2.4, 12.0);
    assert_eq!(idx3, 0);
    assert_eq!(swapped_back[0].id, "a");
    assert_eq!(swapped_back[1].id, "b");

    // Locked segment (`movable(false)`) does not move or swap
    let locked = vec![
        TimelineSegment::new("a", 0.6, 5.4, "Locked").movable(false),
        TimelineSegment::new("b", 6.4, 11.2, "Key Callout"),
    ];
    let locked_out = move_and_swap_segment_with_preview(&locked, 0, 10.5, 2.4, 12.0);
    assert!(!locked_out.swapped);
    assert!(locked_out.preview.is_none());
    assert!((locked_out.segments[0].start - 0.6).abs() < 1e-6);

    // Vertical track row reorder target calculation with hysteresis
    assert_eq!(target_track_index_from_y(115.0, 100.0, 200.0, 4, 0), 0);
    assert_eq!(target_track_index_from_y(175.0, 100.0, 200.0, 4, 0), 1);
    assert_eq!(target_track_index_from_y(285.0, 100.0, 200.0, 4, 1), 3);
}

#[component]
fn StudioTimelineProbe() -> Element {
    rsx! {
        ConnectThemeProvider {
            StudioTimeline {
                duration: 12.0,
                playhead: 3.4,
                playing: true,
                on_scrub: move |_| {},
                tabs: vec![
                    TabOption::new("all", "All Layers"),
                    TabOption::new("video", "Video & Zoom"),
                ],
                active_tab: "all".to_string(),
                tracks: vec![
                    // Default track: no leading icon
                    TimelineTrack::new("video", "Video", "#3b82f6")
                        .with_segments(vec![
                            TimelineSegment::new("c1", 0.0, 6.0, "Main Clip")
                                .with_detail("6.0s")
                                .with_selected(true),
                        ]),
                    // Track with optional image thumbnail
                    TimelineTrack::new("thumb", "Preview Art", "#10b981")
                        .with_image("data:image/svg+xml;utf8,<svg xmlns='http://www.w3.org/2000/svg'/>"),
                    // Track with optional icon enabled
                    TimelineTrack::new("zoom", "Zoom", "#a855f7")
                        .with_icon(IconName::Search)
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
        }
    }
}

#[test]
fn renders_studio_timeline_media_modes_permissions_and_animations() {
    let default_track = TimelineTrack::new("plain", "Plain", "#3b82f6");
    assert_eq!(default_track.leading, TimelineLeading::None);

    let mut vdom = VirtualDom::new(StudioTimelineProbe);
    vdom.rebuild_in_place();
    let html = dioxus_ssr::render(&vdom);
    assert!(html.contains("All Layers"));
    assert!(html.contains("0:03.4"));
    assert!(html.contains("0:12.0"));
    assert!(html.contains("Main Clip"));
    assert!(html.contains("Trim segment start"));
    assert!(html.contains("Trim segment end"));
    assert!(html.contains("cw-tl-playhead-cap"));
    assert!(html.contains("cw-tl-leading-img"));
    assert!(!html.contains("cw-tl-grip"));
    assert!(html.contains("data-draggable=\"true\""));
    assert!(html.contains("data-movable=\"true\""));
    assert!(html.contains("data-playing=\"true\""));
    assert!(html.contains("data-playing-through=\"true\""));
    assert!(html.contains("No zoom keyframes"));
    assert!(html.contains("Generate"));

    // Verify widget drag/move/trim permissions can be disabled cleanly
    let mut locked_vdom = VirtualDom::new(LockedTimelineProbe);
    locked_vdom.rebuild_in_place();
    let locked_html = dioxus_ssr::render(&locked_vdom);
    assert!(locked_html.contains("data-draggable=\"false\""));
    assert!(locked_html.contains("data-movable=\"false\""));
    assert!(!locked_html.contains("Trim segment start"));

    // Verify dashed preview & swap transition CSS rules exist in embedded stylesheet
    let css = embedded_stylesheet();
    assert!(css.contains(".cw-tl-seg-preview"));
    assert!(css.contains(".cw-tl-row-preview"));
    assert!(css.contains("data-swap-glide=\"true\""));
}
