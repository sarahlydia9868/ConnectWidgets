mod assets_slicer;
mod bezier;
mod gizmo;
mod hierarchy_dock;
mod inspector;
mod model;
mod transform_math;
mod view;

pub use assets_slicer::{
    compute_grid_slices, filter_asset_tiles, AssetTile, AssetTileGrid, GridSlicePreview,
    SliceGridSpec, SliceRect,
};
pub use bezier::{BezierPreset, CubicBezierCurve, CubicBezierEditor, BEZIER_PRESETS};
pub use hierarchy_dock::{
    flatten_visible_hierarchy, reorder_hierarchy_node, DockOrientation, HierarchyNode,
    HierarchyTree, ToolDock, ToolDockItem,
};
pub use inspector::{
    apply_alignment_action, compute_scrubbed_value, AlignAction, ScrubNumberInput,
    TransformInspector, TransformValues,
};
pub use model::{
    apply_canvas_resize, snap_canvas_item_guides, AlignmentGuide, CanvasBackdrop, CanvasGhost,
    CanvasHandle, CanvasItem, GuideAxis, MAX_SKEW_DEG,
};
pub use transform_math::{
    apply_canvas_resize_2d, apply_canvas_skew, compute_delta_rotation_deg, compute_local_pivot,
    compute_rotation_deg, invert_stage_delta_2d, local_point_to_stage, normalize_angle_deg,
    project_stage_delta_to_local, relocate_canvas_pivot, set_canvas_pivot_stationary,
    transform_matrix_2d,
};
pub use view::InteractiveCanvas;
