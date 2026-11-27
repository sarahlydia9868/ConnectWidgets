pub mod model;
mod track_row;
pub mod view;

pub use model::{
    clamp_trimmed_segment, clamp_trimmed_segment_bounded, format_timecode, format_timecode_tenths,
    move_and_swap_segment, target_track_index_from_y, time_from_pointer_x, track_color_rgb,
    TimelineSegment, TimelineTrack, TrimEdge, TIMELINE_GUTTER_WIDTH,
};
pub use view::StudioTimeline;
