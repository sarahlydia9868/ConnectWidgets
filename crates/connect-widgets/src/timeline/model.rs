use super::keyframes::TimelineKeyframe;
use crate::icons::IconName;
use crate::theme::normalize_hex;

pub const TIMELINE_GUTTER_WIDTH: f64 = 144.0;
pub const TIMELINE_ROW_HEIGHT: f64 = 44.0;
pub const TIMELINE_ROW_GAP: f64 = 6.0;
pub const TIMELINE_ROW_PITCH: f64 = TIMELINE_ROW_HEIGHT + TIMELINE_ROW_GAP;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TrimEdge {
    Start,
    End,
}

/// Optional leading visual for a timeline track header or segment.
/// Defaults to `None` so widget consumers have clean labels unless they opt in
/// to an `Icon` or custom `Image` URL / data URI.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub enum TimelineLeading {
    #[default]
    None,
    Icon(IconName),
    Image(String),
}

#[derive(Clone, PartialEq, Debug)]
pub struct SegmentSwapPreview {
    pub start: f64,
    pub end: f64,
    pub label: String,
    pub target_seg_id: String,
}

#[derive(Clone, PartialEq, Debug)]
pub struct SegmentMoveOutcome {
    pub segments: Vec<TimelineSegment>,
    pub active_index: usize,
    pub swapped: bool,
    pub preview: Option<SegmentSwapPreview>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct TimelineSegment {
    pub id: String,
    pub start: f64,
    pub end: f64,
    pub label: String,
    pub detail: Option<String>,
    pub leading: TimelineLeading,
    pub selected: bool,
    pub movable: bool,
    pub trimmable: bool,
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
            leading: TimelineLeading::None,
            selected: false,
            movable: true,
            trimmable: true,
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

    pub fn with_icon(mut self, icon: IconName) -> Self {
        self.leading = TimelineLeading::Icon(icon);
        self
    }

    pub fn with_image(mut self, src: impl Into<String>) -> Self {
        self.leading = TimelineLeading::Image(src.into());
        self
    }

    pub fn with_leading(mut self, leading: TimelineLeading) -> Self {
        self.leading = leading;
        self
    }

    pub fn movable(mut self, movable: bool) -> Self {
        self.movable = movable;
        self
    }

    pub fn trimmable(mut self, trimmable: bool) -> Self {
        self.trimmable = trimmable;
        self
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct TimelineTrack {
    pub id: String,
    pub label: String,
    pub leading: TimelineLeading,
    pub color_hex: String,
    pub segments: Vec<TimelineSegment>,
    pub keyframes: Vec<TimelineKeyframe>,
    pub visible: bool,
    pub locked: bool,
    pub draggable: bool,
    pub removable: bool,
    pub empty_prompt: Option<String>,
    pub empty_action_label: Option<String>,
}

impl TimelineTrack {
    pub fn new(
        id: impl Into<String>,
        label: impl Into<String>,
        color_hex: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            leading: TimelineLeading::None,
            color_hex: color_hex.into(),
            segments: Vec::new(),
            keyframes: Vec::new(),
            visible: true,
            locked: false,
            draggable: true,
            removable: false,
            empty_prompt: None,
            empty_action_label: None,
        }
    }

    pub fn with_icon(mut self, icon: IconName) -> Self {
        self.leading = TimelineLeading::Icon(icon);
        self
    }

    pub fn with_image(mut self, src: impl Into<String>) -> Self {
        self.leading = TimelineLeading::Image(src.into());
        self
    }

    pub fn with_leading(mut self, leading: TimelineLeading) -> Self {
        self.leading = leading;
        self
    }

    pub fn with_segments(mut self, segments: Vec<TimelineSegment>) -> Self {
        self.segments = segments;
        self
    }

    pub fn with_keyframes(mut self, keyframes: Vec<TimelineKeyframe>) -> Self {
        self.keyframes = keyframes;
        self
    }

    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    pub fn locked(mut self, locked: bool) -> Self {
        self.locked = locked;
        self
    }

    pub fn draggable(mut self, draggable: bool) -> Self {
        self.draggable = draggable;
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
    clamp_trimmed_segment_bounded(start, end, edge, pointer_time, 0.0, duration, min_len)
}

pub fn clamp_trimmed_segment_bounded(
    start: f64,
    end: f64,
    edge: TrimEdge,
    pointer_time: f64,
    min_bound: f64,
    max_bound: f64,
    min_len: f64,
) -> (f64, f64) {
    let lo = min_bound.max(0.0);
    let safe_min = min_len.max(0.1);
    let hi = max_bound.max(lo + safe_min);
    match edge {
        TrimEdge::Start => {
            let max_start = (end - safe_min).max(lo);
            (pointer_time.clamp(lo, max_start), end.min(hi))
        }
        TrimEdge::End => {
            let min_end = (start + safe_min).min(hi);
            (start.max(lo), pointer_time.clamp(min_end, hi))
        }
    }
}

/// Slides segment `active_idx` horizontally without overlapping neighbors,
/// returning a dashed swap-slot `preview` when pushing into an adjacent segment
/// before crossing the full swap threshold, and swapping cleanly once crossed.
pub fn move_and_swap_segment_with_preview(
    segments: &[TimelineSegment],
    active_idx: usize,
    pointer_time: f64,
    grab_offset: f64,
    duration: f64,
) -> SegmentMoveOutcome {
    if segments.is_empty() || active_idx >= segments.len() || !segments[active_idx].movable {
        return SegmentMoveOutcome {
            segments: segments.to_vec(),
            active_index: active_idx,
            swapped: false,
            preview: None,
        };
    }

    let safe_dur = duration.max(0.5);
    let mut list = segments.to_vec();
    let mut idx = active_idx;
    let seg_len = (list[idx].end - list[idx].start).max(0.1);
    let raw_desired = pointer_time - grab_offset;
    let mut swapped = false;
    let mut preview: Option<SegmentSwapPreview> = None;

    // Move / swap rightward
    while idx + 1 < list.len() {
        let left_bound = if idx == 0 { 0.0 } else { list[idx - 1].end };
        let next_start = list[idx + 1].start;
        let next_end = list[idx + 1].end;
        let next_len = (next_end - next_start).max(0.1);
        let max_before_next = (next_start - seg_len).max(left_bound);

        if raw_desired <= max_before_next {
            break;
        }

        list[idx].start = max_before_next;
        list[idx].end = max_before_next + seg_len;

        if !list[idx + 1].movable {
            break;
        }

        let swapped_next_start = max_before_next;
        let swapped_next_end = swapped_next_start + next_len;
        let swapped_curr_start = swapped_next_end;
        let swapped_curr_end = (swapped_curr_start + seg_len).min(safe_dur);

        let swap_threshold = next_end - (next_len * 0.25).clamp(0.12, 1.2);
        if pointer_time >= swap_threshold {
            list[idx + 1].start = swapped_next_start;
            list[idx + 1].end = swapped_next_end;
            list[idx].start = swapped_curr_start;
            list[idx].end = swapped_curr_end;
            list.swap(idx, idx + 1);
            idx += 1;
            swapped = true;
            preview = None;
        } else {
            if raw_desired > max_before_next + 0.05 {
                preview = Some(SegmentSwapPreview {
                    start: swapped_curr_start,
                    end: swapped_curr_end,
                    label: list[idx].label.clone(),
                    target_seg_id: list[idx + 1].id.clone(),
                });
            }
            break;
        }
    }

    // Move / swap leftward
    if !swapped && preview.is_none() {
        while idx > 0 {
            let right_bound = if idx + 1 < list.len() {
                list[idx + 1].start
            } else {
                safe_dur
            };
            let prev_start = list[idx - 1].start;
            let prev_end = list[idx - 1].end;
            let prev_len = (prev_end - prev_start).max(0.1);
            let min_after_prev = prev_end.min((right_bound - seg_len).max(0.0));

            if raw_desired >= min_after_prev {
                break;
            }

            list[idx].start = min_after_prev;
            list[idx].end = min_after_prev + seg_len;

            if !list[idx - 1].movable {
                break;
            }

            let swapped_curr_start = prev_start;
            let swapped_curr_end = swapped_curr_start + seg_len;
            let swapped_prev_start = swapped_curr_end;
            let swapped_prev_end = swapped_prev_start + prev_len;

            let swap_threshold = prev_start + (prev_len * 0.25).clamp(0.12, 1.2);
            if pointer_time <= swap_threshold {
                list[idx].start = swapped_curr_start;
                list[idx].end = swapped_curr_end;
                list[idx - 1].start = swapped_prev_start;
                list[idx - 1].end = swapped_prev_end;
                list.swap(idx, idx - 1);
                idx -= 1;
                swapped = true;
                preview = None;
            } else {
                if raw_desired < min_after_prev - 0.05 {
                    preview = Some(SegmentSwapPreview {
                        start: swapped_curr_start,
                        end: swapped_curr_end,
                        label: list[idx].label.clone(),
                        target_seg_id: list[idx - 1].id.clone(),
                    });
                }
                break;
            }
        }
    }

    let left_bound = if idx == 0 { 0.0 } else { list[idx - 1].end };
    let right_bound = if idx + 1 < list.len() {
        list[idx + 1].start
    } else {
        safe_dur
    };
    let max_start = (right_bound - seg_len).max(left_bound);
    let final_start = raw_desired.clamp(left_bound, max_start);
    list[idx].start = final_start;
    list[idx].end = (final_start + seg_len).min(right_bound);

    for (i, item) in list.iter_mut().enumerate() {
        item.selected = i == idx;
    }

    SegmentMoveOutcome {
        segments: list,
        active_index: idx,
        swapped,
        preview,
    }
}

pub fn move_and_swap_segment(
    segments: &[TimelineSegment],
    active_idx: usize,
    pointer_time: f64,
    grab_offset: f64,
    duration: f64,
) -> (Vec<TimelineSegment>, usize) {
    let out = move_and_swap_segment_with_preview(
        segments,
        active_idx,
        pointer_time,
        grab_offset,
        duration,
    );
    (out.segments, out.active_index)
}

pub fn target_track_index_from_y(
    client_y: f64,
    origin_y: f64,
    total_height: f64,
    track_count: usize,
    current_idx: usize,
) -> usize {
    if track_count <= 1 || total_height <= 1.0 {
        return 0;
    }
    let cur = current_idx.min(track_count - 1);
    let slot_h = total_height / track_count as f64;
    let rel_y = client_y - origin_y;
    let deadzone = slot_h * 0.16;

    if rel_y > (cur as f64 + 1.0) * slot_h + deadzone
        || rel_y < (cur as f64) * slot_h - deadzone
    {
        ((rel_y / slot_h).floor() as isize).clamp(0, track_count as isize - 1) as usize
    } else {
        cur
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
