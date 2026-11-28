use connect_widgets::{
    apply_alignment_action, apply_canvas_quick_action, apply_canvas_resize, apply_canvas_resize_2d,
    apply_canvas_skew, build_spring_svg_path, clamp_nine_slice_insets, compute_context_bar_anchor,
    compute_delta_rotation_deg, compute_emitter_particles, compute_grid_slices,
    compute_letterbox_bar_height, compute_local_pivot, compute_rotation_deg,
    compute_safe_frame_rect, compute_scrubbed_value, embedded_stylesheet,
    estimate_spring_settling_ms, evaluate_spring_response, filter_asset_tiles,
    flatten_visible_hierarchy, flood_fill_tile_grid, local_point_to_stage, paint_tile_cell,
    project_stage_delta_to_local, relocate_canvas_pivot, reorder_hierarchy_node,
    set_canvas_pivot_stationary, snap_canvas_item_guides, solve_two_bone_ik, AlignAction,
    AssetTile, AssetTileGrid, BlendMode, CanvasBackdrop, CanvasGhost, CanvasHandle, CanvasItem,
    CanvasQuickAction, ConnectThemeProvider, CubicBezierCurve, CubicBezierEditor, GridSlicePreview,
    HierarchyNode, HierarchyTree, IconName, IkChainPreview, InteractiveCanvas, LayerStackEntry,
    LayerStackPanel, NineSliceEditor, NineSliceInsets, ParticleEmitterCard, SafeFrameViewportCard,
    SliceGridSpec, SpringConfig, SpringPhysicsPlayground, TileGridEditor, TileGridModel, ToolDock,
    ToolDockItem, TransformInspector, TransformValues, BEZIER_PRESETS, MAX_SKEW_DEG,
};
use dioxus::prelude::*;

#[test]
fn computes_canvas_resize_rotation_pivot_and_smart_guides() {
    // 8-way resize with minimum clamping and aspect lock
    let (nx, ny, nw, nh) = apply_canvas_resize(
        (100.0, 50.0, 200.0, 100.0),
        CanvasHandle::SouthEast,
        40.0,
        90.0,
        true,
        20.0,
    );
    assert!((nx - 100.0).abs() < 1e-6);
    assert!((ny - 50.0).abs() < 1e-6);
    assert!((nw - 240.0).abs() < 1e-6);
    assert!((nh - 120.0).abs() < 1e-6);

    // West handle clamps minimum width cleanly
    let (wx, _, ww, _) = apply_canvas_resize(
        (100.0, 50.0, 80.0, 60.0),
        CanvasHandle::West,
        200.0,
        0.0,
        false,
        24.0,
    );
    assert!((ww - 24.0).abs() < 1e-6);
    assert!((wx - 156.0).abs() < 1e-6);

    // Rotation angle & 15-deg snapping + relative corner rotation without jump
    let deg = compute_rotation_deg(100.0, 100.0, 200.0, 100.0, true);
    assert!((deg - 90.0).abs() < 1e-6);

    let no_jump = compute_delta_rotation_deg(12.5, 100.0, 100.0, 40.0, 40.0, 40.0, 40.0, false);
    assert!((no_jump - 12.5).abs() < 1e-6);
    let quarter_turn = compute_delta_rotation_deg(10.0, 0.0, 0.0, 100.0, 0.0, 0.0, 100.0, false);
    assert!((quarter_turn - 100.0).abs() < 1e-6);
    let snapped_turn = compute_delta_rotation_deg(8.0, 0.0, 0.0, 100.0, 0.0, 0.0, 100.0, true);
    assert!((snapped_turn - 105.0).abs() < 1e-6);

    // 4-edge 2D skew X/Y and local-space delta projection
    let (lx, ly) = project_stage_delta_to_local(0.0, 30.0, 90.0);
    assert!((lx - 30.0).abs() < 1e-6);
    assert!(ly.abs() < 1e-6);

    let (sx_south, sy_south) = apply_canvas_skew(
        (0.0, 0.0),
        (120.0, 100.0),
        (0.5, 0.5),
        CanvasHandle::SkewSouth,
        50.0,
        0.0,
        false,
    );
    assert!((sx_south - 45.0).abs() < 1e-6);
    assert!(sy_south.abs() < 1e-6);

    let (sx_north, _) = apply_canvas_skew(
        (0.0, 0.0),
        (120.0, 100.0),
        (0.5, 0.5),
        CanvasHandle::SkewNorth,
        50.0,
        0.0,
        false,
    );
    assert!((sx_north + 45.0).abs() < 1e-6);

    let (_, sy_east_clamped) = apply_canvas_skew(
        (0.0, 0.0),
        (100.0, 100.0),
        (0.5, 0.5),
        CanvasHandle::SkewEast,
        0.0,
        9999.0,
        true,
    );
    assert!((sy_east_clamped - MAX_SKEW_DEG).abs() < 1e-6);

    // Local normalized pivot calculation
    let item = CanvasItem::new("a", "Sprite", 100.0, 100.0, 200.0, 100.0);
    let (px, py) = compute_local_pivot(&item, 150.0, 175.0);
    assert!((px - 0.25).abs() < 1e-6);
    assert!((py - 0.75).abs() < 1e-6);

    // Smart alignment guide snapping to stage center (300, 200)
    let (sx, sy, guides) =
        snap_canvas_item_guides("a", 197.0, 148.0, 200.0, 100.0, &[item], 600.0, 400.0, 6.0);
    assert!((sx - 200.0).abs() < 1e-6);
    assert!((sy - 150.0).abs() < 1e-6);
    assert_eq!(guides.len(), 2);

    // Relocating transform point on rotated + skewed sprite keeps every sprite vertex stationary
    let banner = CanvasItem::new("b", "Title Banner", 140.0, 90.0, 150.0, 56.0)
        .with_rotation(-73.5)
        .with_skew(24.0, -15.0);
    let sample_pts = [
        (0.0, 0.0),
        (150.0, 0.0),
        (150.0, 56.0),
        (0.0, 56.0),
        (75.0, 28.0),
    ];
    let before_stage: Vec<(f64, f64)> = sample_pts
        .iter()
        .map(|&(u, v)| local_point_to_stage(&banner, u, v))
        .collect();
    let orig_piv_stage = banner.pivot_stage_coords();

    let (nx, ny, npx, npy) = relocate_canvas_pivot(
        (banner.x, banner.y, banner.width, banner.height),
        banner.rotation_deg,
        (banner.skew_x_deg, banner.skew_y_deg),
        (banner.pivot_x, banner.pivot_y),
        18.0,
        -22.0,
        false,
    );
    let mut moved_piv = banner.clone();
    moved_piv.x = nx;
    moved_piv.y = ny;
    moved_piv.pivot_x = npx;
    moved_piv.pivot_y = npy;

    let new_piv_stage = moved_piv.pivot_stage_coords();
    assert!((new_piv_stage.0 - (orig_piv_stage.0 + 18.0)).abs() < 1e-9);
    assert!((new_piv_stage.1 - (orig_piv_stage.1 - 22.0)).abs() < 1e-9);

    for ((u, v), (bx, by)) in sample_pts.iter().copied().zip(before_stage.iter().copied()) {
        let (ax, ay) = local_point_to_stage(&moved_piv, u, v);
        assert!((ax - bx).abs() < 1e-9);
        assert!((ay - by).abs() < 1e-9);
    }

    // Double-click reset back to (0.5, 0.5) also keeps sprite completely stationary
    let (rx, ry, rpx, rpy) = set_canvas_pivot_stationary(
        (moved_piv.x, moved_piv.y),
        (moved_piv.width, moved_piv.height),
        moved_piv.rotation_deg,
        (moved_piv.skew_x_deg, moved_piv.skew_y_deg),
        (moved_piv.pivot_x, moved_piv.pivot_y),
        (0.5, 0.5),
    );
    let mut reset_item = moved_piv.clone();
    reset_item.x = rx;
    reset_item.y = ry;
    reset_item.pivot_x = rpx;
    reset_item.pivot_y = rpy;
    for ((u, v), (bx, by)) in sample_pts.iter().copied().zip(before_stage.iter().copied()) {
        let (ax, ay) = local_point_to_stage(&reset_item, u, v);
        assert!((ax - bx).abs() < 1e-9);
        assert!((ay - by).abs() < 1e-9);
    }

    // Resizing SouthEast handle on rotated + skewed + custom-pivoted item pins NorthWest (0, 0)
    let nw_before = local_point_to_stage(&moved_piv, 0.0, 0.0);
    let (rsx, rsy, rsw, rsh) = apply_canvas_resize_2d(
        (moved_piv.x, moved_piv.y, moved_piv.width, moved_piv.height),
        moved_piv.rotation_deg,
        (moved_piv.skew_x_deg, moved_piv.skew_y_deg),
        (moved_piv.pivot_x, moved_piv.pivot_y),
        CanvasHandle::SouthEast,
        25.0,
        15.0,
        false,
        false,
        20.0,
    );
    let mut resized = moved_piv.clone();
    resized.x = rsx;
    resized.y = rsy;
    resized.width = rsw;
    resized.height = rsh;
    let nw_after = local_point_to_stage(&resized, 0.0, 0.0);
    assert!((nw_after.0 - nw_before.0).abs() < 1e-9);
    assert!((nw_after.1 - nw_before.1).abs() < 1e-9);
}

#[component]
fn CanvasProbe() -> Element {
    rsx! {
        ConnectThemeProvider {
            InteractiveCanvas {
                stage_width: 560.0,
                stage_height: 315.0,
                selected_id: Some("hero".to_string()),
                backdrop: CanvasBackdrop::Grid,
                items: vec![
                    CanvasItem::new("hero", "Hero Sprite", 120.0, 80.0, 140.0, 120.0)
                        .with_ghosts(vec![CanvasGhost::new(90.0, 80.0, 140.0, 120.0, "#f43f5e")]),
                ],
            }
            CubicBezierEditor {
                value: CubicBezierCurve::default(),
            }
            TransformInspector {
                value: TransformValues::default(),
                keyframed_props: vec!["x".to_string()],
                on_keyframe_property: Some(EventHandler::new(move |_| {})),
            }
            ToolDock {
                items: vec![
                    ToolDockItem::new("select", "Select", IconName::MousePointer).with_shortcut("V"),
                ],
            }
            HierarchyTree {
                nodes: vec![
                    HierarchyNode::new("root", "Root Group"),
                    HierarchyNode::new("child", "Child Sprite").with_parent("root"),
                ],
            }
            AssetTileGrid {
                tiles: vec![
                    AssetTile::new("spr-1", "Hero Idle", "#38bdf8")
                        .with_category("Sprites")
                        .with_dimensions(128, 128),
                ],
            }
            GridSlicePreview {
                spec: SliceGridSpec::default(),
                selected_indices: vec![0, 2],
            }
            LayerStackPanel {
                layers: vec![
                    LayerStackEntry::new("rim", "Rim Glow", "#38bdf8")
                        .with_blend(BlendMode::Screen)
                        .with_opacity(80.0),
                ],
            }
            TileGridEditor {
                model: TileGridModel::new(6, 6),
            }
            NineSliceEditor {
                value: NineSliceInsets::default(),
            }
            IkChainPreview {}
            SpringPhysicsPlayground {}
            ParticleEmitterCard { count: 16 }
            SafeFrameViewportCard {}
        }
    }
}

#[test]
fn filters_asset_tiles_and_computes_grid_slices() {
    let tiles = vec![
        AssetTile::new("a", "Hero Idle", "#38bdf8").with_category("Characters"),
        AssetTile::new("b", "Spark Burst", "#f59e0b").with_category("VFX"),
    ];
    let by_cat = filter_asset_tiles(&tiles, "", Some("VFX"));
    assert_eq!(by_cat.len(), 1);
    assert_eq!(by_cat[0].id, "b");

    let by_query = filter_asset_tiles(&tiles, "hero", None);
    assert_eq!(by_query.len(), 1);
    assert_eq!(by_query[0].id, "a");

    let slices = compute_grid_slices(SliceGridSpec {
        sheet_width: 200,
        sheet_height: 100,
        columns: 4,
        rows: 2,
        padding_px: 0,
        spacing_px: 0,
    });
    assert_eq!(slices.len(), 8);
    assert!((slices[0].width - 50.0).abs() < 1e-6);
    assert!((slices[0].height - 50.0).abs() < 1e-6);
    assert!((slices[5].x - 50.0).abs() < 1e-6);
    assert!((slices[5].y - 50.0).abs() < 1e-6);
}

#[test]
fn flattens_and_reorders_hierarchy_without_cycles() {
    let nodes = vec![
        HierarchyNode::new("root", "Root"),
        HierarchyNode::new("child", "Child").with_parent("root"),
        HierarchyNode::new("bg", "Background"),
    ];
    let flat = flatten_visible_hierarchy(&nodes);
    assert_eq!(flat, vec![(0, 0), (1, 1), (2, 0)]);

    // Cycle attempt (nesting ancestor `root` inside its own descendant `child`) is rejected
    let unchanged = reorder_hierarchy_node(&nodes, "root", "child", true);
    assert_eq!(unchanged[0].parent_id, None);

    // Nesting `bg` inside `child` succeeds cleanly
    let nested = reorder_hierarchy_node(&nodes, "bg", "child", true);
    let bg_node = nested.iter().find(|n| n.id == "bg").unwrap();
    assert_eq!(bg_node.parent_id.as_deref(), Some("child"));
}

#[test]
fn scrubs_numeric_values_and_aligns_transforms() {
    let normal = compute_scrubbed_value(100.0, 20.0, 1.0, 0.0, 500.0, false, false, 1);
    assert!((normal - 110.0).abs() < 1e-6);

    let fast = compute_scrubbed_value(100.0, 20.0, 1.0, 0.0, 500.0, true, false, 1);
    assert!((fast - 150.0).abs() < 1e-6);

    let fine = compute_scrubbed_value(100.0, 20.0, 1.0, 0.0, 500.0, false, true, 2);
    assert!((fine - 101.0).abs() < 1e-6);

    let centered = apply_alignment_action(
        TransformValues {
            x: 10.0,
            y: 10.0,
            width: 100.0,
            height: 60.0,
            rotation_deg: 0.0,
            skew_x_deg: 0.0,
            skew_y_deg: 0.0,
            opacity_pct: 100.0,
        },
        AlignAction::CenterH,
        500.0,
        300.0,
    );
    assert!((centered.x - 200.0).abs() < 1e-6);
}

#[test]
fn evaluates_cubic_bezier_curve_and_renders_editor() {
    let linear = BEZIER_PRESETS[0].curve;
    assert_eq!(linear.to_css_string(), "cubic-bezier(0.00, 0.00, 1.00, 1.00)");
    assert!((linear.sample_y(0.5) - 0.5).abs() < 1e-3);

    let overshoot = CubicBezierCurve::new(0.34, 1.32, 0.64, 1.0);
    assert!(overshoot.sample_y(0.6) > 1.0);
}

#[test]
fn renders_interactive_canvas_gizmo_handles_and_ghosts() {
    let mut vdom = VirtualDom::new(CanvasProbe);
    vdom.rebuild_in_place();
    let html = dioxus_ssr::render(&vdom);
    assert!(html.contains("cw-canvas-stage"));
    assert!(html.contains("data-backdrop=\"grid\""));
    assert!(html.contains("Hero Sprite"));
    assert!(html.contains("cw-canvas-ghost"));
    assert!(html.contains("cw-gizmo-frame"));
    assert!(html.contains("Resize bottom-right"));
    assert!(html.contains("Rotate item top-left"));
    assert!(html.contains("Rotate item bottom-right"));
    assert!(!html.contains("cw-gizmo-rot-knob"));
    assert!(!html.contains("cw-gizmo-rot-stem"));
    assert!(html.contains("Skew top edge"));
    assert!(html.contains("Skew right edge"));
    assert!(html.contains("Pivot anchor point"));
    assert!(html.contains("Skew X"));
    assert!(html.contains("Skew Y"));
    assert!(html.contains("cw-bezier-card"));
    assert!(html.contains("Control point P1"));
    assert!(html.contains("cw-inspector-card"));
    assert!(html.contains("cw-scrub-field"));
    assert!(html.contains("Lock aspect ratio"));
    assert!(html.contains("cw-tooldock"));
    assert!(html.contains("cw-hierarchy"));
    assert!(html.contains("Child Sprite"));
    assert!(html.contains("cw-asset-panel"));
    assert!(html.contains("128×128"));
    assert!(html.contains("cw-slicer-card"));
    assert!(html.contains("Slice frame #0"));
    assert!(html.contains("Selected layer quick actions"));
    assert!(html.contains("Duplicate layer"));
    assert!(html.contains("Rim Glow"));
    assert!(html.contains("Screen · 80%"));
    assert_eq!(BlendMode::ColorDodge.css_mix_blend_mode(), "color-dodge");
    assert!(html.contains("Pixel tilemap canvas"));
    assert!(html.contains("9-slice border guide viewport"));

    let mut tg = TileGridModel::new(4, 4);
    paint_tile_cell(&mut tg, 0, 1, Some("#38bdf8"), true, false);
    assert_eq!(tg.get(3, 1), Some("#38bdf8"));
    flood_fill_tile_grid(&mut tg, 1, 1, Some("#10b981"));
    assert_eq!(tg.get(2, 2), Some("#10b981"));
    assert_eq!(tg.get(0, 1), Some("#38bdf8"));
    let ns = clamp_nine_slice_insets(NineSliceInsets {
        left_pct: 60.0,
        right_pct: 60.0,
        top_pct: 2.0,
        bottom_pct: 20.0,
    });
    assert!(ns.left_pct + ns.right_pct <= 92.1);
    assert!(html.contains("2D Two-Bone IK Limb Solver"));

    let ik = solve_two_bone_ik((0.0, 0.0), (120.0, 60.0), 90.0, 80.0, false);
    assert!(ik.reachable);
    let d1 = (ik.joint.0 - ik.root.0).hypot(ik.joint.1 - ik.root.1);
    let d2 = (ik.effector.0 - ik.joint.0).hypot(ik.effector.1 - ik.joint.1);
    assert!((d1 - 90.0).abs() < 1e-6);
    assert!((d2 - 80.0).abs() < 1e-6);
    let stretched = solve_two_bone_ik((0.0, 0.0), (500.0, 0.0), 90.0, 80.0, false);
    assert!(!stretched.reachable);
    assert!((stretched.effector.0 - 170.0).abs() < 1e-3);

    let spring_under = SpringConfig::new(260.0, 10.0, 1.0);
    assert_eq!(spring_under.regime_label(), "Underdamped");
    assert!((evaluate_spring_response(spring_under, 0.0)).abs() < 1e-9);
    assert!((evaluate_spring_response(spring_under, 2.5) - 1.0).abs() < 0.02);
    assert!(estimate_spring_settling_ms(spring_under) > 200);
    assert!(build_spring_svg_path(spring_under, 1.2, 300.0, 120.0).starts_with("M "));
    assert_eq!(compute_emitter_particles((100.0, 100.0), 12, 90.0, 80.0, 0.5).len(), 12);
    assert!(html.contains("Spring Harmonic Oscillator"));
    assert!(html.contains("2D VFX Particle Emitter"));
    assert!(html.contains("ACTION SAFE 90%"));
    let (sfx, sfy, sfw, sfh) = compute_safe_frame_rect(1000.0, 500.0, 0.80);
    assert!((sfx - 100.0).abs() < 1e-6 && (sfy - 50.0).abs() < 1e-6);
    assert!((sfw - 800.0).abs() < 1e-6 && (sfh - 400.0).abs() < 1e-6);
    assert!(compute_letterbox_bar_height(1920.0, 1080.0, 2.35) > 120.0);

    let mut action_items = vec![
        CanvasItem::new("a", "Base", 10.0, 20.0, 80.0, 60.0).with_rotation(15.0),
    ];
    let (anc_x, anc_y) = compute_context_bar_anchor(&action_items[0], (560.0, 315.0));
    assert!(anc_x >= 112.0);
    assert!(anc_y > action_items[0].y);
    let dup_id = apply_canvas_quick_action(&mut action_items, "a", CanvasQuickAction::Duplicate)
        .expect("duplicated id");
    assert_eq!(action_items.len(), 2);
    assert_eq!(
        apply_canvas_quick_action(&mut action_items, "a", CanvasQuickAction::ResetTransform),
        Some("a".to_string())
    );
    assert_eq!(action_items[0].rotation_deg, 0.0);
    assert!(apply_canvas_quick_action(&mut action_items, &dup_id, CanvasQuickAction::Delete).is_none());
    assert_eq!(action_items.len(), 1);

    let css = embedded_stylesheet();
    assert!(css.contains(".cw-canvas-shell"));
    assert!(css.contains(".cw-gizmo-handle"));
}
