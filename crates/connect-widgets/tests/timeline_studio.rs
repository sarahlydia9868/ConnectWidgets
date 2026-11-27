use connect_widgets::{
    clamp_trimmed_segment, clamp_trimmed_segment_bounded, format_timecode, format_timecode_tenths,
    move_and_swap_segment, target_track_index_from_y, time_from_pointer_x, track_color_rgb,
    ConnectThemeProvider, IconName, StudioTimeline, TabOption, TimelineSegment, TimelineTrack,
    TrimEdge,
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
fn moves_segments_without_overlap_and_swaps_when_dragged_past_neighbor() {
    let base = vec![
        TimelineSegment::new("a", 0.6, 5.4, "Title Overlay"),
        TimelineSegment::new("b", 6.4, 11.2, "Key Callout"),
    ];

    // Pushing right into neighbor stops flush against 6.4s without overlapping
    let (pushed, idx1) = move_and_swap_segment(&base, 0, 7.2, 2.4, 12.0);
    assert_eq!(idx1, 0);
    assert!((pushed[0].start - 1.6).abs() < 1e-6);
    assert!((pushed[0].end - 6.4).abs() < 1e-6);
    assert!((pushed[1].start - 6.4).abs() < 1e-6);
    assert!(pushed[0].end <= pushed[1].start);

    // Dragging all the way past Key Callout swaps their order cleanly with zero overlap
    let (swapped, idx2) = move_and_swap_segment(&base, 0, 11.0, 2.4, 12.0);
    assert_eq!(idx2, 1);
    assert_eq!(swapped[0].id, "b");
    assert_eq!(swapped[1].id, "a");
    assert!(swapped[0].end <= swapped[1].start + 1e-9);
    assert!(((swapped[0].end - swapped[0].start) - 4.8).abs() < 1e-6);
    assert!(((swapped[1].end - swapped[1].start) - 4.8).abs() < 1e-6);

    // Dragging back all the way left swaps them back
    let (swapped_back, idx3) = move_and_swap_segment(&swapped, 1, 1.7, 2.4, 12.0);
    assert_eq!(idx3, 0);
    assert_eq!(swapped_back[0].id, "a");
    assert_eq!(swapped_back[1].id, "b");
    assert!(swapped_back[0].end <= swapped_back[1].start + 1e-9);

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
                    TabOption::new("all", "All Layers").with_icon(IconName::Layers),
                    TabOption::new("video", "Video & Zoom").with_icon(IconName::Film),
                ],
                active_tab: "all".to_string(),
                on_tab_change: Some(EventHandler::new(move |_| {})),
                on_toggle_play: Some(EventHandler::new(move |_| {})),
                on_select_segment: Some(EventHandler::new(move |_| {})),
                on_trim_segment: Some(EventHandler::new(move |_| {})),
                on_move_segments: Some(EventHandler::new(move |_| {})),
                on_reorder_track: Some(EventHandler::new(move |_| {})),
                on_remove_track: Some(EventHandler::new(move |_| {})),
                on_empty_track_action: Some(EventHandler::new(move |_| {})),
                tracks: vec![
                    TimelineTrack::new("video", "Video", IconName::Film, "#3b82f6")
                        .with_segments(vec![
                            TimelineSegment::new("c1", 0.0, 6.0, "Main Clip")
                                .with_detail("6.0s")
                                .with_selected(true),
                        ]),
                    TimelineTrack::new("zoom", "Zoom", IconName::Search, "#a855f7")
                        .removable(true)
                        .with_empty_cta("No zoom keyframes", "Generate"),
                ],
            }
        }
    }
}

#[test]
fn renders_studio_timeline_with_tabs_playhead_and_trim_handles() {
    let mut vdom = VirtualDom::new(StudioTimelineProbe);
    vdom.rebuild_in_place();
    let html = dioxus_ssr::render(&vdom);
    assert!(html.contains("All Layers"));
    assert!(html.contains("Video &amp; Zoom") || html.contains("Video & Zoom"));
    assert!(html.contains("0:03.4"));
    assert!(html.contains("0:12.0"));
    assert!(html.contains("Main Clip"));
    assert!(html.contains("Trim segment start"));
    assert!(html.contains("Trim segment end"));
    assert!(html.contains("cw-tl-playhead-cap"));
    assert!(html.contains("cw-tl-grip"));
    assert!(html.contains("data-draggable=\"true\""));
    assert!(html.contains("data-playing=\"true\""));
    assert!(html.contains("data-playing-through=\"true\""));
    assert!(html.contains("No zoom keyframes"));
    assert!(html.contains("Generate"));
}
