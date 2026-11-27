pub mod model;
mod track_row;
pub mod view;

pub use model::{
    clamp_trimmed_segment, format_timecode, format_timecode_tenths, time_from_pointer_x,
    track_color_rgb, TimelineSegment, TimelineTrack, TrimEdge, TIMELINE_GUTTER_WIDTH,
};
pub use view::StudioTimeline;
