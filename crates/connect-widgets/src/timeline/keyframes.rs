#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum KeyframeEasing {
    #[default]
    Linear,
    Ease,
    Hold,
}

impl KeyframeEasing {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Linear => "linear",
            Self::Ease => "ease",
            Self::Hold => "hold",
        }
    }

    pub const fn cycle_next(self) -> Self {
        match self {
            Self::Linear => Self::Ease,
            Self::Ease => Self::Hold,
            Self::Hold => Self::Linear,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WorkAreaEdge {
    In,
    Out,
}

#[derive(Clone, PartialEq, Debug)]
pub struct TimelineKeyframe {
    pub id: String,
    pub time: f64,
    pub easing: KeyframeEasing,
    pub label: Option<String>,
    pub selected: bool,
}

impl TimelineKeyframe {
    pub fn new(id: impl Into<String>, time: f64) -> Self {
        Self {
            id: id.into(),
            time: time.max(0.0),
            easing: KeyframeEasing::Linear,
            label: None,
            selected: false,
        }
    }

    pub fn with_easing(mut self, easing: KeyframeEasing) -> Self {
        self.easing = easing;
        self
    }

    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn with_selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}

/// Snaps `time` to the nearest `1 / fps` frame step when `snap_fps` is `Some(fps > 0)`,
/// clamping within `[0.0, duration]`.
pub fn snap_timeline_time(time: f64, snap_fps: Option<u32>, duration: f64) -> f64 {
    let safe_dur = duration.max(0.1);
    let clamped = time.clamp(0.0, safe_dur);
    match snap_fps {
        Some(fps) if fps > 0 => {
            let step = 1.0 / (fps as f64);
            ((clamped / step).round() * step).clamp(0.0, safe_dur)
        }
        _ => clamped,
    }
}

/// Clamps loop work-area bounds `(in_time, out_time)` inside `[0.0, duration]`.
pub fn clamp_work_area(in_time: f64, out_time: f64, duration: f64, min_span: f64) -> (f64, f64) {
    let safe_dur = duration.max(0.5);
    let span = min_span.clamp(0.1, safe_dur);
    let lo = in_time.clamp(0.0, (safe_dur - span).max(0.0));
    let hi = out_time.clamp(lo + span, safe_dur);
    (lo, hi)
}

pub fn clamp_work_area_edge(
    in_time: f64,
    out_time: f64,
    edge: WorkAreaEdge,
    pointer_time: f64,
    snap_fps: Option<u32>,
    duration: f64,
    min_span: f64,
) -> (f64, f64) {
    let safe_dur = duration.max(0.5);
    let span = min_span.clamp(0.1, safe_dur);
    let snapped = snap_timeline_time(pointer_time, snap_fps, safe_dur);
    match edge {
        WorkAreaEdge::In => {
            let next_in = snapped.clamp(0.0, (out_time - span).max(0.0));
            (next_in, out_time.clamp(next_in + span, safe_dur))
        }
        WorkAreaEdge::Out => {
            let next_out = snapped.clamp((in_time + span).min(safe_dur), safe_dur);
            (in_time.clamp(0.0, next_out - span), next_out)
        }
    }
}

/// Moves `keyframes[active_idx]` to `target_time` (snapped if `snap_fps` is set),
/// keeping keyframes sorted by time and returning `(updated_keyframes, new_active_idx)`.
pub fn move_keyframe_time(
    keyframes: &[TimelineKeyframe],
    active_idx: usize,
    target_time: f64,
    snap_fps: Option<u32>,
    duration: f64,
) -> (Vec<TimelineKeyframe>, usize) {
    if keyframes.is_empty() || active_idx >= keyframes.len() {
        return (keyframes.to_vec(), active_idx);
    }
    let snapped = snap_timeline_time(target_time, snap_fps, duration);
    let active_id = keyframes[active_idx].id.clone();
    let mut list = keyframes.to_vec();
    for (i, kf) in list.iter_mut().enumerate() {
        if i == active_idx {
            kf.time = snapped;
            kf.selected = true;
        } else {
            kf.selected = false;
        }
    }
    list.sort_by(|a, b| a.time.total_cmp(&b.time).then_with(|| a.id.cmp(&b.id)));
    let next_idx = list.iter().position(|k| k.id == active_id).unwrap_or(0);
    (list, next_idx)
}

/// Inserts a new keyframe at `time` (or removes an existing one within `tolerance`),
/// returning the sorted keyframe list.
pub fn toggle_keyframe_at_time(
    keyframes: &[TimelineKeyframe],
    time: f64,
    snap_fps: Option<u32>,
    duration: f64,
    tolerance: f64,
    new_id: impl Into<String>,
    easing: KeyframeEasing,
) -> Vec<TimelineKeyframe> {
    let snapped = snap_timeline_time(time, snap_fps, duration);
    let tol = tolerance.max(0.02);
    if let Some(pos) = keyframes.iter().position(|k| (k.time - snapped).abs() <= tol) {
        let mut list = keyframes.to_vec();
        list.remove(pos);
        return list;
    }
    let mut list = keyframes.to_vec();
    for k in &mut list {
        k.selected = false;
    }
    list.push(
        TimelineKeyframe::new(new_id, snapped)
            .with_easing(easing)
            .with_selected(true),
    );
    list.sort_by(|a, b| a.time.total_cmp(&b.time).then_with(|| a.id.cmp(&b.id)));
    list
}
