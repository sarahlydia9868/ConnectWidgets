mod assets_slicer;
mod bezier;
mod context_bar;
mod gizmo;
mod hierarchy_dock;
mod ik_chain;
mod inspector;
mod layer_stack;
mod minimap;
mod model;
mod nine_slice;
mod node_graph;
mod node_graph_model;
mod rulers_marquee;
mod safe_frames;
mod spring_physics;
mod tile_painter;
mod transform_math;
mod view;

pub use assets_slicer::{
    compute_grid_slices, filter_asset_tiles, AssetTile, AssetTileGrid, GridSlicePreview,
    SliceGridSpec, SliceRect,
};
pub use bezier::{BezierPreset, CubicBezierCurve, CubicBezierEditor, BEZIER_PRESETS};
pub use context_bar::{
    apply_canvas_quick_action, compute_context_bar_anchor, CanvasQuickAction, ContextualFloatingBar,
};
pub use hierarchy_dock::{
    flatten_visible_hierarchy, reorder_hierarchy_node, DockOrientation, HierarchyNode,
    HierarchyTree, ToolDock, ToolDockItem,
};
pub use ik_chain::{solve_two_bone_ik, IkChainPreview, IkSolution};
pub use inspector::{
    apply_alignment_action, compute_scrubbed_value, AlignAction, ScrubNumberInput,
    TransformInspector, TransformValues,
};
pub use layer_stack::{BlendMode, LayerStackEntry, LayerStackPanel};
pub use minimap::{compute_minimap_lens, CanvasMinimap};
pub use model::{
    apply_canvas_resize, snap_canvas_item_guides, AlignmentGuide, CanvasBackdrop, CanvasGhost,
    CanvasHandle, CanvasItem, GuideAxis, MAX_SKEW_DEG,
};
pub use nine_slice::{clamp_nine_slice_insets, NineSliceEditor, NineSliceInsets};
pub use node_graph::{build_node_wire_path, GraphEdge, GraphNode, GraphPort, NodeGraphEditor};
pub use rulers_marquee::{
    build_motion_path_svg, compute_ruler_ticks, items_intersecting_marquee, normalize_marquee_rect,
    CanvasRuler, CustomCanvasGuide, MarqueeBox, MotionPathOverlay, MotionPathPoint, OnionSkinRange,
    OnionSkinRangeBar,
};
pub use safe_frames::{
    compute_letterbox_bar_height, compute_safe_frame_rect, SafeFrameConfig, SafeFrameOverlay,
    SafeFrameViewportCard,
};
pub use spring_physics::{
    build_spring_svg_path, compute_emitter_particles, estimate_spring_settling_ms,
    evaluate_spring_response, ParticleEmitterCard, ParticleSample, SpringConfig,
    SpringPhysicsPlayground,
};
pub use tile_painter::{
    flood_fill_tile_grid, paint_tile_cell, PaintTool, TileGridEditor, TileGridModel,
};
pub use transform_math::{
    apply_canvas_resize_2d, apply_canvas_skew, compute_delta_rotation_deg, compute_local_pivot,
    compute_rotation_deg, invert_stage_delta_2d, local_point_to_stage, normalize_angle_deg,
    project_stage_delta_to_local, relocate_canvas_pivot, set_canvas_pivot_stationary,
    transform_matrix_2d,
};
pub use view::InteractiveCanvas;
