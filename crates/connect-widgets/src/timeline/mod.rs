pub mod audio_eq;
pub mod cue_markers;
pub mod dope_sheet;
mod drag;
pub mod keyframes;
mod lane_items;
pub mod model;
mod track_row;
pub mod transport_bar;
pub mod view;
pub mod waveform;

pub use audio_eq::{
    build_eq_curve_svg_paths, evaluate_eq_response_db, format_freq_hz, norm_to_freq_hz, EqBand,
    EqBandKind, ParametricEqGraph, SpectrumBars,
};
pub use cue_markers::{
    active_subtitle_at_time, find_nearest_marker_index, format_webvtt_cue_block, step_marker_time,
    SubtitleCue, SubtitleCueEditor, TimelineMarker, TimelineMarkerBar,
};
pub use dope_sheet::{
    build_keyframe_curve_svg_path, evaluate_keyframe_curve, sort_curve_keyframes, CurveKeyframe,
    KeyframeCurveEditor,
};
pub use keyframes::{
    clamp_work_area, clamp_work_area_edge, move_keyframe_time, snap_timeline_time,
    toggle_keyframe_at_time, KeyframeEasing, TimelineKeyframe, WorkAreaEdge,
};
pub use model::{
    clamp_trimmed_segment, clamp_trimmed_segment_bounded, format_timecode, format_timecode_tenths,
    move_and_swap_segment, move_and_swap_segment_with_preview, target_track_index_from_y,
    time_from_pointer_x, track_color_rgb, SegmentMoveOutcome, SegmentSwapPreview, TimelineLeading,
    TimelineSegment, TimelineTrack, TrimEdge, TIMELINE_GUTTER_WIDTH, TIMELINE_ROW_GAP,
    TIMELINE_ROW_HEIGHT, TIMELINE_ROW_PITCH,
};
pub use transport_bar::{format_smpte_timecode, TransportControlBar};
pub use view::StudioTimeline;
pub use waveform::AudioWaveformScrubber;
