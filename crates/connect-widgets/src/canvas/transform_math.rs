use super::model::{apply_canvas_resize, CanvasHandle, CanvasItem, MAX_SKEW_DEG};

pub fn normalize_angle_deg(mut deg: f64) -> f64 {
    while deg > 180.0 {
        deg -= 360.0;
    }
    while deg <= -180.0 {
        deg += 360.0;
    }
    deg
}

/// Returns the 2x2 linear matrix `[m00, m01, m10, m11]` for CSS
/// `rotate(rotation_deg) skewX(skew_x_deg) skewY(skew_y_deg)`.
/// Notice `det(M) == 1.0` for all angles.
pub fn transform_matrix_2d(rotation_deg: f64, skew_x_deg: f64, skew_y_deg: f64) -> [f64; 4] {
    let (s, c) = rotation_deg.to_radians().sin_cos();
    let tx = skew_x_deg.to_radians().tan();
    let ty = skew_y_deg.to_radians().tan();
    let s00 = 1.0 + tx * ty;
    [
        c * s00 - s * ty,
        c * tx - s,
        s * s00 + c * ty,
        s * tx + c,
    ]
}

/// Maps a stage-space delta `(dx, dy)` through the exact inverse `M^-1` of the item's
/// 2D rotation + skew matrix into local item pixel space.
pub fn invert_stage_delta_2d(
    dx: f64,
    dy: f64,
    rotation_deg: f64,
    skew_x_deg: f64,
    skew_y_deg: f64,
) -> (f64, f64) {
    let [m00, m01, m10, m11] = transform_matrix_2d(rotation_deg, skew_x_deg, skew_y_deg);
    (m11 * dx - m01 * dy, -m10 * dx + m00 * dy)
}

/// Maps any local pixel coordinate `(u, v)` (`0..=width`, `0..=height`) of `item`
/// to its rendered stage coordinate.
pub fn local_point_to_stage(item: &CanvasItem, u: f64, v: f64) -> (f64, f64) {
    let [m00, m01, m10, m11] =
        transform_matrix_2d(item.rotation_deg, item.skew_x_deg, item.skew_y_deg);
    let ox = item.width * item.pivot_x;
    let oy = item.height * item.pivot_y;
    let du = u - ox;
    let dv = v - oy;
    (
        item.x + ox + m00 * du + m01 * dv,
        item.y + oy + m10 * du + m11 * dv,
    )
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
    let px = pivot.0.clamp(-1.0, 2.0);
    let py = pivot.1.clamp(-1.0, 2.0);

    match handle {
        CanvasHandle::SkewNorth => {
            let arm_y = -(h * py).abs().max(20.0);
            let next_sx = (sx0.to_radians().tan() + local_dx / arm_y)
                .atan()
                .to_degrees();
            (quantize_skew_deg(next_sx, snap_step), sy0)
        }
        CanvasHandle::SkewSouth => {
            let arm_y = (h * (1.0 - py)).abs().max(20.0);
            let next_sx = (sx0.to_radians().tan() + local_dx / arm_y)
                .atan()
                .to_degrees();
            (quantize_skew_deg(next_sx, snap_step), sy0)
        }
        CanvasHandle::SkewWest => {
            let arm_x = -(w * px).abs().max(20.0);
            let next_sy = (sy0.to_radians().tan() + local_dy / arm_x)
                .atan()
                .to_degrees();
            (sx0, quantize_skew_deg(next_sy, snap_step))
        }
        CanvasHandle::SkewEast => {
            let arm_x = (w * (1.0 - px)).abs().max(20.0);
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
    let (do_x, do_y) = invert_stage_delta_2d(
        stage_px - piv_sx,
        stage_py - piv_sy,
        item.rotation_deg,
        item.skew_x_deg,
        item.skew_y_deg,
    );
    let lx = item.width * item.pivot_x + do_x;
    let ly = item.height * item.pivot_y + do_y;
    (
        (lx / item.width.max(1.0)).clamp(0.0, 1.0),
        (ly / item.height.max(1.0)).clamp(0.0, 1.0),
    )
}

/// Updates an item's normalized pivot to `next_pivot` and returns `(nx, ny, next_px, next_py)`
/// with exact `(M - I) * delta_origin` compensation so the rendered sprite stays completely
/// stationary on stage (Adobe Animate Free Transform behavior).
pub fn set_canvas_pivot_stationary(
    orig_pos: (f64, f64),
    size: (f64, f64),
    rotation_deg: f64,
    skew: (f64, f64),
    orig_pivot: (f64, f64),
    next_pivot: (f64, f64),
) -> (f64, f64, f64, f64) {
    let (x0, y0) = orig_pos;
    let w = size.0.max(1.0);
    let h = size.1.max(1.0);
    let [m00, m01, m10, m11] = transform_matrix_2d(rotation_deg, skew.0, skew.1);
    let do_x = (next_pivot.0 - orig_pivot.0) * w;
    let do_y = (next_pivot.1 - orig_pivot.1) * h;
    let nx = x0 + (m00 - 1.0) * do_x + m01 * do_y;
    let ny = y0 + m10 * do_x + (m11 - 1.0) * do_y;
    (nx, ny, next_pivot.0, next_pivot.1)
}

/// Relocates the transform pivot by stage delta `(stage_dx, stage_dy)` from the pointer-down
/// snapshot without moving any rendered pixel of the sprite. Holding Shift snaps to 0.5 anchors.
pub fn relocate_canvas_pivot(
    orig_rect: (f64, f64, f64, f64),
    rotation_deg: f64,
    skew: (f64, f64),
    orig_pivot: (f64, f64),
    stage_dx: f64,
    stage_dy: f64,
    snap_anchors: bool,
) -> (f64, f64, f64, f64) {
    let (x0, y0, raw_w, raw_h) = orig_rect;
    let w = raw_w.max(1.0);
    let h = raw_h.max(1.0);
    let (do_x, do_y) = invert_stage_delta_2d(stage_dx, stage_dy, rotation_deg, skew.0, skew.1);
    let mut npx = ((orig_pivot.0 * w + do_x) / w).clamp(-1.0, 2.0);
    let mut npy = ((orig_pivot.1 * h + do_y) / h).clamp(-1.0, 2.0);
    if snap_anchors {
        npx = ((npx * 2.0).round() * 0.5).clamp(-1.0, 2.0);
        npy = ((npy * 2.0).round() * 0.5).clamp(-1.0, 2.0);
    }
    set_canvas_pivot_stationary((x0, y0), (w, h), rotation_deg, skew, orig_pivot, (npx, npy))
}

/// Resizes a rotated/skewed item in local space while pinning the opposite edge/corner
/// (or the transform pivot when `around_pivot` is true) stationary in stage coordinates.
pub fn apply_canvas_resize_2d(
    orig_rect: (f64, f64, f64, f64),
    rotation_deg: f64,
    skew: (f64, f64),
    pivot: (f64, f64),
    handle: CanvasHandle,
    stage_dx: f64,
    stage_dy: f64,
    keep_aspect: bool,
    around_pivot: bool,
    min_size: f64,
) -> (f64, f64, f64, f64) {
    let (ox, oy, ow, oh) = orig_rect;
    let (ldx, ldy) = invert_stage_delta_2d(stage_dx, stage_dy, rotation_deg, skew.0, skew.1);
    let scale_mult = if around_pivot { 2.0 } else { 1.0 };
    let (_, _, nw, nh) = apply_canvas_resize(
        (0.0, 0.0, ow, oh),
        handle,
        ldx * scale_mult,
        ldy * scale_mult,
        keep_aspect,
        min_size,
    );

    let (ax, ay) = if around_pivot {
        pivot
    } else {
        match handle {
            CanvasHandle::East => (0.0, 0.5),
            CanvasHandle::West => (1.0, 0.5),
            CanvasHandle::South => (0.5, 0.0),
            CanvasHandle::North => (0.5, 1.0),
            CanvasHandle::SouthEast => (0.0, 0.0),
            CanvasHandle::NorthEast => (0.0, 1.0),
            CanvasHandle::SouthWest => (1.0, 0.0),
            CanvasHandle::NorthWest => (1.0, 1.0),
            _ => pivot,
        }
    };

    let [m00, m01, m10, m11] = transform_matrix_2d(rotation_deg, skew.0, skew.1);
    let dw = ow - nw;
    let dh = oh - nh;
    let o_dx = pivot.0 * dw;
    let o_dy = pivot.1 * dh;
    let vx = (ax - pivot.0) * dw;
    let vy = (ay - pivot.1) * dh;
    let nx = ox + o_dx + m00 * vx + m01 * vy;
    let ny = oy + o_dy + m10 * vx + m11 * vy;
    (nx, ny, nw, nh)
}
