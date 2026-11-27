#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CanvasBackdrop {
    None,
    #[default]
    Checkerboard,
    Grid,
    Dots,
}

impl CanvasBackdrop {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Checkerboard => "checkerboard",
            Self::Grid => "grid",
            Self::Dots => "dots",
        }
    }
}

pub const MAX_SKEW_DEG: f64 = 75.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CanvasHandle {
    Move,
    North,
    South,
    East,
    West,
    NorthEast,
    NorthWest,
    SouthEast,
    SouthWest,
    Rotate,
    RotateNorthWest,
    RotateNorthEast,
    RotateSouthEast,
    RotateSouthWest,
    SkewNorth,
    SkewSouth,
    SkewEast,
    SkewWest,
    Pivot,
}

impl CanvasHandle {
    pub const fn is_rotate(self) -> bool {
        matches!(
            self,
            Self::Rotate
                | Self::RotateNorthWest
                | Self::RotateNorthEast
                | Self::RotateSouthEast
                | Self::RotateSouthWest
        )
    }

    pub const fn is_skew(self) -> bool {
        matches!(
            self,
            Self::SkewNorth | Self::SkewSouth | Self::SkewEast | Self::SkewWest
        )
    }

    pub const fn cursor(self) -> &'static str {
        match self {
            Self::Move => "grabbing",
            Self::North | Self::South => "ns-resize",
            Self::East | Self::West => "ew-resize",
            Self::NorthEast | Self::SouthWest => "nesw-resize",
            Self::NorthWest | Self::SouthEast => "nwse-resize",
            Self::Rotate
            | Self::RotateNorthWest
            | Self::RotateNorthEast
            | Self::RotateSouthEast
            | Self::RotateSouthWest => "grabbing",
            Self::SkewNorth | Self::SkewSouth => "ew-resize",
            Self::SkewEast | Self::SkewWest => "ns-resize",
            Self::Pivot => "crosshair",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GuideAxis {
    Vertical,
    Horizontal,
}

#[derive(Clone, PartialEq, Debug)]
pub struct AlignmentGuide {
    pub axis: GuideAxis,
    pub position: f64,
}

/// Optional translucent echo / reference frame (usable for onion-skinning or before/after overlays).
#[derive(Clone, PartialEq, Debug)]
pub struct CanvasGhost {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub rotation_deg: f64,
    pub skew_x_deg: f64,
    pub skew_y_deg: f64,
    pub tint_hex: String,
    pub opacity: f64,
}

impl CanvasGhost {
    pub fn new(x: f64, y: f64, width: f64, height: f64, tint_hex: impl Into<String>) -> Self {
        Self {
            x,
            y,
            width: width.max(8.0),
            height: height.max(8.0),
            rotation_deg: 0.0,
            skew_x_deg: 0.0,
            skew_y_deg: 0.0,
            tint_hex: tint_hex.into(),
            opacity: 0.35,
        }
    }

    pub fn with_rotation(mut self, deg: f64) -> Self {
        self.rotation_deg = deg;
        self
    }

    pub fn with_skew(mut self, skew_x_deg: f64, skew_y_deg: f64) -> Self {
        self.skew_x_deg = skew_x_deg.clamp(-MAX_SKEW_DEG, MAX_SKEW_DEG);
        self.skew_y_deg = skew_y_deg.clamp(-MAX_SKEW_DEG, MAX_SKEW_DEG);
        self
    }

    pub fn with_opacity(mut self, opacity: f64) -> Self {
        self.opacity = opacity.clamp(0.05, 0.9);
        self
    }

    pub fn css_transform(&self) -> String {
        format!(
            "rotate({:.2}deg) skewX({:.2}deg) skewY({:.2}deg)",
            self.rotation_deg, self.skew_x_deg, self.skew_y_deg
        )
    }
}

/// General-purpose 2D transformable visual element on an `InteractiveCanvas`.
#[derive(Clone, PartialEq, Debug)]
pub struct CanvasItem {
    pub id: String,
    pub label: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub rotation_deg: f64,
    pub skew_x_deg: f64,
    pub skew_y_deg: f64,
    pub pivot_x: f64,
    pub pivot_y: f64,
    pub opacity: f64,
    pub color_hex: String,
    pub image_src: Option<String>,
    pub visible: bool,
    pub locked: bool,
    pub ghosts: Vec<CanvasGhost>,
}

impl CanvasItem {
    pub fn new(
        id: impl Into<String>,
        label: impl Into<String>,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            x,
            y,
            width: width.max(16.0),
            height: height.max(16.0),
            rotation_deg: 0.0,
            skew_x_deg: 0.0,
            skew_y_deg: 0.0,
            pivot_x: 0.5,
            pivot_y: 0.5,
            opacity: 1.0,
            color_hex: "#3b82f6".to_string(),
            image_src: None,
            visible: true,
            locked: false,
            ghosts: Vec::new(),
        }
    }

    pub fn with_color(mut self, hex: impl Into<String>) -> Self {
        self.color_hex = hex.into();
        self
    }

    pub fn with_image(mut self, src: impl Into<String>) -> Self {
        self.image_src = Some(src.into());
        self
    }

    pub fn with_rotation(mut self, deg: f64) -> Self {
        self.rotation_deg = deg;
        self
    }

    pub fn with_skew(mut self, skew_x_deg: f64, skew_y_deg: f64) -> Self {
        self.skew_x_deg = skew_x_deg.clamp(-MAX_SKEW_DEG, MAX_SKEW_DEG);
        self.skew_y_deg = skew_y_deg.clamp(-MAX_SKEW_DEG, MAX_SKEW_DEG);
        self
    }

    pub fn with_pivot(mut self, px: f64, py: f64) -> Self {
        self.pivot_x = px.clamp(0.0, 1.0);
        self.pivot_y = py.clamp(0.0, 1.0);
        self
    }

    pub fn with_opacity(mut self, opacity: f64) -> Self {
        self.opacity = opacity.clamp(0.05, 1.0);
        self
    }

    pub fn with_ghosts(mut self, ghosts: Vec<CanvasGhost>) -> Self {
        self.ghosts = ghosts;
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

    pub fn pivot_stage_coords(&self) -> (f64, f64) {
        (
            self.x + self.width * self.pivot_x,
            self.y + self.height * self.pivot_y,
        )
    }

    pub fn css_transform(&self) -> String {
        format!(
            "rotate({:.2}deg) skewX({:.2}deg) skewY({:.2}deg)",
            self.rotation_deg, self.skew_x_deg, self.skew_y_deg
        )
    }
}

/// Computes 8-way resize bounds `(x, y, width, height)` with minimum size clamping
/// and optional aspect-ratio preservation.
pub fn apply_canvas_resize(
    orig: (f64, f64, f64, f64),
    handle: CanvasHandle,
    dx: f64,
    dy: f64,
    keep_aspect: bool,
    min_size: f64,
) -> (f64, f64, f64, f64) {
    let (ox, oy, ow, oh) = orig;
    let safe_min = min_size.max(12.0);
    let aspect = (ow / oh.max(1.0)).max(0.05);

    let (mut nx, mut ny, mut nw, mut nh) = match handle {
        CanvasHandle::East => (ox, oy, (ow + dx).max(safe_min), oh),
        CanvasHandle::West => {
            let w = (ow - dx).max(safe_min);
            (ox + (ow - w), oy, w, oh)
        }
        CanvasHandle::South => (ox, oy, ow, (oh + dy).max(safe_min)),
        CanvasHandle::North => {
            let h = (oh - dy).max(safe_min);
            (ox, oy + (oh - h), ow, h)
        }
        CanvasHandle::SouthEast => (ox, oy, (ow + dx).max(safe_min), (oh + dy).max(safe_min)),
        CanvasHandle::NorthEast => {
            let h = (oh - dy).max(safe_min);
            (ox, oy + (oh - h), (ow + dx).max(safe_min), h)
        }
        CanvasHandle::SouthWest => {
            let w = (ow - dx).max(safe_min);
            (ox + (ow - w), oy, w, (oh + dy).max(safe_min))
        }
        CanvasHandle::NorthWest => {
            let w = (ow - dx).max(safe_min);
            let h = (oh - dy).max(safe_min);
            (ox + (ow - w), oy + (oh - h), w, h)
        }
        _ => (ox, oy, ow, oh),
    };

    if keep_aspect {
        match handle {
            CanvasHandle::North | CanvasHandle::South => {
                nw = (nh * aspect).max(safe_min);
            }
            _ => {
                let next_h = (nw / aspect).max(safe_min);
                if matches!(
                    handle,
                    CanvasHandle::NorthEast | CanvasHandle::NorthWest
                ) {
                    ny = oy + (oh - next_h);
                }
                if matches!(
                    handle,
                    CanvasHandle::NorthWest | CanvasHandle::SouthWest
                ) {
                    nx = ox + (ow - nw);
                }
                nh = next_h;
            }
        }
    }

    (nx, ny, nw, nh)
}

/// Snaps `(desired_x, desired_y)` of an item of size `(w, h)` to stage center and
/// sibling edges/centers within `threshold`, returning `(snapped_x, snapped_y, guides)`.
pub fn snap_canvas_item_guides(
    active_id: &str,
    desired_x: f64,
    desired_y: f64,
    w: f64,
    h: f64,
    items: &[CanvasItem],
    stage_w: f64,
    stage_h: f64,
    threshold: f64,
) -> (f64, f64, Vec<AlignmentGuide>) {
    let mut x_targets = vec![0.0, stage_w * 0.5, stage_w];
    let mut y_targets = vec![0.0, stage_h * 0.5, stage_h];
    for other in items {
        if other.id != active_id && other.visible {
            x_targets.extend([other.x, other.x + other.width * 0.5, other.x + other.width]);
            y_targets.extend([other.y, other.y + other.height * 0.5, other.y + other.height]);
        }
    }

    let mut snapped_x = desired_x;
    let mut snapped_y = desired_y;
    let mut guides = Vec::new();

    let x_anchors = [0.0, w * 0.5, w];
    let mut best_dx = threshold;
    let mut matched_gx = None;
    for anchor in x_anchors {
        let edge = desired_x + anchor;
        for &target in &x_targets {
            let dist = (edge - target).abs();
            if dist <= best_dx {
                best_dx = dist;
                snapped_x = target - anchor;
                matched_gx = Some(target);
            }
        }
    }
    if let Some(gx) = matched_gx {
        guides.push(AlignmentGuide {
            axis: GuideAxis::Vertical,
            position: gx,
        });
    }

    let y_anchors = [0.0, h * 0.5, h];
    let mut best_dy = threshold;
    let mut matched_gy = None;
    for anchor in y_anchors {
        let edge = desired_y + anchor;
        for &target in &y_targets {
            let dist = (edge - target).abs();
            if dist <= best_dy {
                best_dy = dist;
                snapped_y = target - anchor;
                matched_gy = Some(target);
            }
        }
    }
    if let Some(gy) = matched_gy {
        guides.push(AlignmentGuide {
            axis: GuideAxis::Horizontal,
            position: gy,
        });
    }

    (snapped_x, snapped_y, guides)
}

pub fn normalize_angle_deg(mut deg: f64) -> f64 {
    while deg > 180.0 {
        deg -= 360.0;
    }
    while deg <= -180.0 {
        deg += 360.0;
    }
    deg
}

pub fn compute_rotation_deg(
    pivot_x: f64,
    pivot_y: f64,
    pointer_x: f64,
    pointer_y: f64,
    snap_step: bool,
) -> f64 {
    let rad = (pointer_y - pivot_y).atan2(pointer_x - pivot_x);
    let deg = normalize_angle_deg(rad.to_degrees() + 90.0);
    if snap_step {
        normalize_angle_deg((deg / 15.0).round() * 15.0)
    } else {
        (deg * 10.0).round() / 10.0
    }
}

/// Computes smooth relative rotation from any corner/zone around `(pivot_x, pivot_y)`
/// without snapping the item's angle on initial pointer down.
pub fn compute_delta_rotation_deg(
    orig_rotation_deg: f64,
    pivot_x: f64,
    pivot_y: f64,
    start_px: f64,
    start_py: f64,
    cur_px: f64,
    cur_py: f64,
    snap_step: bool,
) -> f64 {
    let a0 = (start_py - pivot_y).atan2(start_px - pivot_x);
    let a1 = (cur_py - pivot_y).atan2(cur_px - pivot_x);
    let raw = normalize_angle_deg(orig_rotation_deg + (a1 - a0).to_degrees());
    if snap_step {
        normalize_angle_deg((raw / 15.0).round() * 15.0)
    } else {
        (raw * 10.0).round() / 10.0
    }
}

/// Rotates a stage-space pointer delta `(dx, dy)` into an item's local unrotated axes.
pub fn project_stage_delta_to_local(dx: f64, dy: f64, rotation_deg: f64) -> (f64, f64) {
    let rad = rotation_deg.to_radians();
    let (s, c) = rad.sin_cos();
    (dx * c + dy * s, -dx * s + dy * c)
}

fn quantize_skew_deg(deg: f64, snap_step: bool) -> f64 {
    let clamped = deg.clamp(-MAX_SKEW_DEG, MAX_SKEW_DEG);
    if snap_step {
        ((clamped / 5.0).round() * 5.0).clamp(-MAX_SKEW_DEG, MAX_SKEW_DEG)
    } else {
        (clamped * 10.0).round() / 10.0
    }
}

/// Computes updated 2D `(skew_x_deg, skew_y_deg)` from dragging any of the 4 frame edges
/// in the item's local unrotated coordinate space.
pub fn apply_canvas_skew(
    orig_skew: (f64, f64),
    size: (f64, f64),
    pivot: (f64, f64),
    handle: CanvasHandle,
    local_dx: f64,
    local_dy: f64,
    snap_step: bool,
) -> (f64, f64) {
    let (sx0, sy0) = orig_skew;
    let w = size.0.max(16.0);
    let h = size.1.max(16.0);
    let px = pivot.0.clamp(0.0, 1.0);
    let py = pivot.1.clamp(0.0, 1.0);

    match handle {
        CanvasHandle::SkewNorth => {
            let arm_y = -(h * py).max(20.0);
            let next_sx = (sx0.to_radians().tan() + local_dx / arm_y)
                .atan()
                .to_degrees();
            (quantize_skew_deg(next_sx, snap_step), sy0)
        }
        CanvasHandle::SkewSouth => {
            let arm_y = (h * (1.0 - py)).max(20.0);
            let next_sx = (sx0.to_radians().tan() + local_dx / arm_y)
                .atan()
                .to_degrees();
            (quantize_skew_deg(next_sx, snap_step), sy0)
        }
        CanvasHandle::SkewWest => {
            let arm_x = -(w * px).max(20.0);
            let next_sy = (sy0.to_radians().tan() + local_dy / arm_x)
                .atan()
                .to_degrees();
            (sx0, quantize_skew_deg(next_sy, snap_step))
        }
        CanvasHandle::SkewEast => {
            let arm_x = (w * (1.0 - px)).max(20.0);
            let next_sy = (sy0.to_radians().tan() + local_dy / arm_x)
                .atan()
                .to_degrees();
            (sx0, quantize_skew_deg(next_sy, snap_step))
        }
        _ => (sx0, sy0),
    }
}

pub fn compute_local_pivot(item: &CanvasItem, stage_px: f64, stage_py: f64) -> (f64, f64) {
    let (piv_sx, piv_sy) = item.pivot_stage_coords();
    let (rx, ry) =
        project_stage_delta_to_local(stage_px - piv_sx, stage_py - piv_sy, item.rotation_deg);
    let tsx = item.skew_x_deg.to_radians().tan();
    let tsy = item.skew_y_deg.to_radians().tan();
    let u = rx - ry * tsx;
    let v = ry - u * tsy;
    let lx = item.width * item.pivot_x + u;
    let ly = item.height * item.pivot_y + v;
    (
        (lx / item.width.max(1.0)).clamp(0.0, 1.0),
        (ly / item.height.max(1.0)).clamp(0.0, 1.0),
    )
}
