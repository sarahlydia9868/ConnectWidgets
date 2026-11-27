use crate::icons::IconName;
use crate::theme::normalize_hex;

pub const TIMELINE_GUTTER_WIDTH: f64 = 132.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TrimEdge {
    Start,
    End,
}

#[derive(Clone, PartialEq, Debug)]
pub struct TimelineSegment {
    pub id: String,
    pub start: f64,
    pub end: f64,
    pub label: String,
    pub detail: Option<String>,
    pub selected: bool,
}

impl TimelineSegment {
    pub fn new(id: impl Into<String>, start: f64, end: f64, label: impl Into<String>) -> Self {
        let s = start.max(0.0);
        let e = end.max(s + 0.1);
        Self {
            id: id.into(),
            start: s,
            end: e,
            label: label.into(),
            detail: None,
            selected: false,
        }
    }

    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn with_selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct TimelineTrack {
    pub id: String,
    pub label: String,
    pub icon: IconName,
    pub color_hex: String,
    pub segments: Vec<TimelineSegment>,
    pub removable: bool,
    pub empty_prompt: Option<String>,
    pub empty_action_label: Option<String>,
}

impl TimelineTrack {
    pub fn new(
        id: impl Into<String>,
        label: impl Into<String>,
        icon: IconName,
        color_hex: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon,
            color_hex: color_hex.into(),
            segments: Vec::new(),
            removable: false,
            empty_prompt: None,
            empty_action_label: None,
        }
    }

    pub fn with_segments(mut self, segments: Vec<TimelineSegment>) -> Self {
        self.segments = segments;
        self
    }

    pub fn removable(mut self, removable: bool) -> Self {
        self.removable = removable;
        self
    }

    pub fn with_empty_cta(
        mut self,
        prompt: impl Into<String>,
        action_label: impl Into<String>,
    ) -> Self {
        self.empty_prompt = Some(prompt.into());
        self.empty_action_label = Some(action_label.into());
        self
    }
}

pub fn track_color_rgb(hex: &str) -> String {
    let normalized = normalize_hex(hex);
    let clean = &normalized[1..];
    let r = u8::from_str_radix(&clean[0..2], 16).unwrap_or(59);
    let g = u8::from_str_radix(&clean[2..4], 16).unwrap_or(130);
    let b = u8::from_str_radix(&clean[4..6], 16).unwrap_or(246);
    format!("{r}, {g}, {b}")
}

pub fn time_from_pointer_x(client_x: f64, origin_x: f64, width: f64, duration: f64) -> f64 {
    if width <= 1.0 || duration <= 0.0 {
        return 0.0;
    }
    let frac = ((client_x - origin_x) / width).clamp(0.0, 1.0);
    frac * duration
}

pub fn clamp_trimmed_segment(
    start: f64,
    end: f64,
    edge: TrimEdge,
    pointer_time: f64,
    duration: f64,
    min_len: f64,
) -> (f64, f64) {
    let safe_dur = duration.max(min_len);
    let safe_min = min_len.max(0.1);
    match edge {
        TrimEdge::Start => {
            let max_start = (end - safe_min).max(0.0);
            (pointer_time.clamp(0.0, max_start), end.min(safe_dur))
        }
        TrimEdge::End => {
            let min_end = (start + safe_min).min(safe_dur);
            (start.max(0.0), pointer_time.clamp(min_end, safe_dur))
        }
    }
}

pub fn format_timecode(seconds: f64) -> String {
    let total = seconds.max(0.0).floor() as u32;
    let mins = total / 60;
    let secs = total % 60;
    format!("{mins}:{secs:02}")
}

pub fn format_timecode_tenths(seconds: f64) -> String {
    let clamped = seconds.max(0.0);
    let total_tenths = (clamped * 10.0).round() as u32;
    let mins = total_tenths / 600;
    let secs = (total_tenths / 10) % 60;
    let tenths = total_tenths % 10;
    format!("{mins}:{secs:02}.{tenths}")
}
