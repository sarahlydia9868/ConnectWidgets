use std::rc::Rc;

use dioxus::prelude::*;

pub use super::node_graph_model::{build_node_wire_path, GraphEdge, GraphNode, GraphPort};
use super::model::touch_pinch_metrics;
use super::node_graph_model::NODE_WIDTH;
use crate::icons::IconName;
use crate::inputs::{ButtonVariant, ControlSize, IconButton};
use crate::studio::timeline::track_color_rgb;

#[derive(Clone, PartialEq)]
enum GraphDrag {
    Idle,
    Pan {
        start_cx: f64,
        start_cy: f64,
        orig_pan: (f64, f64),
    },
    Pinch {
        start_dist: f64,
        orig_zoom: f64,
        start_mid: (f64, f64),
        orig_pan: (f64, f64),
    },
    MoveNodes {
        start_cx: f64,
        start_cy: f64,
        origins: Vec<(usize, f64, f64)>,
    },
    Wire {
        from_node: String,
        from_port: String,
        x0: f64,
        y0: f64,
        cur_x: f64,
        cur_y: f64,
    },
}

#[component]
pub fn NodeGraphEditor(
    nodes: Vec<GraphNode>,
    edges: Vec<GraphEdge>,
    #[props(default)] selected_node_ids: Vec<String>,
    #[props(default)] on_change_nodes: Option<EventHandler<Vec<GraphNode>>>,
    #[props(default)] on_change_edges: Option<EventHandler<Vec<GraphEdge>>>,
    #[props(default)] on_select_nodes: Option<EventHandler<Vec<String>>>,
    #[props(default)] style: String,
) -> Element {
    let mut prev_nodes = use_signal(|| nodes.clone());
    let mut live_nodes = use_signal(|| nodes.clone());
    let mut prev_edges = use_signal(|| edges.clone());
    let mut live_edges = use_signal(|| edges.clone());
    let mut live_sel = use_signal(|| selected_node_ids.clone());
    let mut pan = use_signal(|| (0.0_f64, 0.0_f64));
    let mut zoom = use_signal(|| 1.0_f64);
    let mut fit_zoom = use_signal(|| 1.0_f64);
    let mut drag = use_signal(|| GraphDrag::Idle);
    let mut edge_seq = use_signal(|| 100_u32);

    let mut shell_el: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let mut shell_orig = use_signal(|| (0.0_f64, 0.0_f64));

    if *prev_nodes.peek() != nodes {
        prev_nodes.set(nodes.clone());
        live_nodes.set(nodes);
    }
    if *prev_edges.peek() != edges {
        prev_edges.set(edges.clone());
        live_edges.set(edges);
    }

    let z = zoom();
    let (px, py) = pan();
    let cur_nodes = live_nodes.read().clone();
    let cur_edges = live_edges.read().clone();
    let sel_ids = live_sel.read().clone();
    let active_drag = drag();
    let is_dragging = !matches!(active_drag, GraphDrag::Idle);

    let refresh_shell_orig = move || {
        spawn(async move {
            if let Some(el) = shell_el() {
                if let Ok(r) = el.get_client_rect().await {
                    shell_orig.set((r.origin.x, r.origin.y));
                }
            }
        });
    };

    let mut step_drag = move |cx: f64, cy: f64| {
        let cur_z = zoom().max(0.25);
        match drag() {
            GraphDrag::Idle | GraphDrag::Pinch { .. } => {}
            GraphDrag::Pan { start_cx, start_cy, orig_pan } => {
                pan.set((orig_pan.0 + (cx - start_cx), orig_pan.1 + (cy - start_cy)));
            }
            GraphDrag::MoveNodes { start_cx, start_cy, origins } => {
                let dx = (cx - start_cx) / cur_z;
                let dy = (cy - start_cy) / cur_z;
                let mut next = live_nodes.read().clone();
                for (idx, ox, oy) in origins {
                    if let Some(n) = next.get_mut(idx) {
                        n.x = (ox + dx).round();
                        n.y = (oy + dy).round();
                    }
                }
                live_nodes.set(next.clone());
                if let Some(cb) = &on_change_nodes {
                    cb.call(next);
                }
            }
            GraphDrag::Wire { from_node, from_port, x0, y0, .. } => {
                let (sox, soy) = shell_orig();
                let (p_x, p_y) = pan();
                let gx = (cx - sox - p_x) / cur_z;
                let gy = (cy - soy - p_y) / cur_z;
                drag.set(GraphDrag::Wire { from_node, from_port, x0, y0, cur_x: gx, cur_y: gy });
            }
        }
    };

    let mut finish_drag = move |snap_radius: f64| {
        if let GraphDrag::Wire { from_node, from_port, cur_x, cur_y, .. } = drag() {
            let snapshot = live_nodes.read().clone();
            let mut target_hit: Option<(String, String)> = None;
            for nd in &snapshot {
                if nd.id == from_node {
                    continue;
                }
                for inp in &nd.inputs {
                    if let Some((ix, iy)) = nd.input_port_coords(&inp.id) {
                        if (cur_x - ix).hypot(cur_y - iy) <= snap_radius {
                            target_hit = Some((nd.id.clone(), inp.id.clone()));
                            break;
                        }
                    }
                }
            }
            if let Some((to_node, to_port)) = target_hit {
                let mut next_e = live_edges.read().clone();
                let exists = next_e.iter().any(|e| {
                    e.from_node == from_node
                        && e.from_port == from_port
                        && e.to_node == to_node
                        && e.to_port == to_port
                });
                if !exists {
                    next_e.retain(|e| !(e.to_node == to_node && e.to_port == to_port));
                    let seq = edge_seq() + 1;
                    edge_seq.set(seq);
                    next_e.push(GraphEdge::new(
                        format!("edge-{seq}"),
                        from_node,
                        from_port,
                        to_node,
                        to_port,
                    ));
                    live_edges.set(next_e.clone());
                    if let Some(cb) = &on_change_edges {
                        cb.call(next_e);
                    }
                }
            }
        }
        drag.set(GraphDrag::Idle);
    };

    let mut begin_node_drag = move |n_idx: usize, nid_sel: String, cx: f64, cy: f64, shift: bool| {
        refresh_shell_orig();
        let mut next_sel = live_sel.read().clone();
        if shift {
            if let Some(pos) = next_sel.iter().position(|x| x == &nid_sel) {
                next_sel.remove(pos);
            } else {
                next_sel.push(nid_sel.clone());
            }
        } else if !next_sel.iter().any(|x| x == &nid_sel) {
            next_sel = vec![nid_sel];
        }
        live_sel.set(next_sel.clone());
        if let Some(cb) = &on_select_nodes {
            cb.call(next_sel.clone());
        }
        let snap_nodes = live_nodes.read().clone();
        let mut origins = Vec::new();
        for (i, item) in snap_nodes.iter().enumerate() {
            if next_sel.iter().any(|s| s == &item.id) || i == n_idx {
                origins.push((i, item.x, item.y));
            }
        }
        drag.set(GraphDrag::MoveNodes { start_cx: cx, start_cy: cy, origins });
    };

    rsx! {
        if is_dragging {
            div {
                style: "position:fixed;inset:0;z-index:9999;cursor:var(--cw-cursor-grabbing);user-select:none;touch-action:none;",
                onmousemove: move |evt| {
                    if evt.data().held_buttons().is_empty() {
                        drag.set(GraphDrag::Idle);
                        return;
                    }
                    let c = evt.data().client_coordinates();
                    step_drag(c.x, c.y);
                },
                onmouseup: move |evt| {
                    let c = evt.data().client_coordinates();
                    step_drag(c.x, c.y);
                    finish_drag(18.0);
                },
            }
        }

        div {
            aria_label: "Interactive node graph editor",
            class: "cw-nodegraph-shell",
            style: "{style}",
            onmounted: move |evt| {
                let rc = evt.data();
                shell_el.set(Some(rc.clone()));
                let max_x = live_nodes
                    .peek()
                    .iter()
                    .map(|n| n.x + NODE_WIDTH + 28.0)
                    .fold(480.0_f64, f64::max);
                spawn(async move {
                    if let Ok(r) = rc.get_client_rect().await {
                        shell_orig.set((r.origin.x, r.origin.y));
                        if r.size.width > 0.0 && r.size.width < max_x {
                            let fz = (r.size.width / max_x).clamp(0.45, 1.0);
                            fit_zoom.set(fz);
                            zoom.set(fz);
                        }
                    }
                });
            },
            onmouseenter: move |_| refresh_shell_orig(),
            onmousedown: move |evt| {
                evt.prevent_default();
                refresh_shell_orig();
                live_sel.set(Vec::new());
                if let Some(cb) = &on_select_nodes {
                    cb.call(Vec::new());
                }
                let c = evt.data().client_coordinates();
                drag.set(GraphDrag::Pan { start_cx: c.x, start_cy: c.y, orig_pan: pan() });
            },
            ontouchstart: move |evt| {
                let touches = evt.data().touches();
                if let Some((dist, mid)) = touch_pinch_metrics(&touches) {
                    evt.prevent_default();
                    drag.set(GraphDrag::Pinch {
                        start_dist: dist,
                        orig_zoom: zoom(),
                        start_mid: mid,
                        orig_pan: pan(),
                    });
                } else if let Some(t) = touches.first() {
                    evt.prevent_default();
                    refresh_shell_orig();
                    live_sel.set(Vec::new());
                    if let Some(cb) = &on_select_nodes {
                        cb.call(Vec::new());
                    }
                    let c = t.client_coordinates();
                    drag.set(GraphDrag::Pan { start_cx: c.x, start_cy: c.y, orig_pan: pan() });
                }
            },
            ontouchmove: move |evt| {
                let touches = evt.data().touches();
                if let Some((dist, mid)) = touch_pinch_metrics(&touches) {
                    evt.prevent_default();
                    match drag() {
                        GraphDrag::Pinch { start_dist, orig_zoom, start_mid, orig_pan } => {
                            zoom.set((orig_zoom * (dist / start_dist)).clamp(0.3, 2.2));
                            pan.set((orig_pan.0 + (mid.0 - start_mid.0), orig_pan.1 + (mid.1 - start_mid.1)));
                        }
                        _ => {
                            drag.set(GraphDrag::Pinch {
                                start_dist: dist,
                                orig_zoom: zoom(),
                                start_mid: mid,
                                orig_pan: pan(),
                            });
                        }
                    }
                } else if !matches!(drag(), GraphDrag::Idle | GraphDrag::Pinch { .. }) {
                    if let Some(t) = touches.first() {
                        evt.prevent_default();
                        let c = t.client_coordinates();
                        step_drag(c.x, c.y);
                    }
                }
            },
            ontouchend: move |_| finish_drag(28.0),
            ontouchcancel: move |_| drag.set(GraphDrag::Idle),

            div {
                class: "cw-nodegraph-plane",
                style: "transform:translate({px:.1}px,{py:.1}px) scale({z:.3});",
                svg {
                    class: "cw-nodegraph-svg",
                    view_box: "0 0 1600 900",
                    for edge in cur_edges.iter() {
                        if let (Some(src_n), Some(dst_n)) = (
                            cur_nodes.iter().find(|n| n.id == edge.from_node),
                            cur_nodes.iter().find(|n| n.id == edge.to_node),
                        ) {
                            if let (Some((x0, y0)), Some((x1, y1))) = (
                                src_n.output_port_coords(&edge.from_port),
                                dst_n.input_port_coords(&edge.to_port),
                            ) {
                                {
                                    let eid = edge.id.clone();
                                    let eid_touch = edge.id.clone();
                                    let d_str = build_node_wire_path(x0, y0, x1, y1);
                                    let stroke_hex = src_n.accent_hex.clone();
                                    rsx! {
                                        path {
                                            key: "{edge.id}",
                                            d: "{d_str}",
                                            class: "cw-nodegraph-wire",
                                            stroke: "{stroke_hex}",
                                            onclick: move |evt| {
                                                evt.stop_propagation();
                                                let mut next_e = live_edges.read().clone();
                                                next_e.retain(|e| e.id != eid);
                                                live_edges.set(next_e.clone());
                                                if let Some(cb) = &on_change_edges {
                                                    cb.call(next_e);
                                                }
                                            },
                                            ontouchstart: move |evt| {
                                                evt.stop_propagation();
                                                evt.prevent_default();
                                                let mut next_e = live_edges.read().clone();
                                                next_e.retain(|e| e.id != eid_touch);
                                                live_edges.set(next_e.clone());
                                                if let Some(cb) = &on_change_edges {
                                                    cb.call(next_e);
                                                }
                                            },
                                        }
                                    }
                                }
                            }
                        }
                    }

                    if let GraphDrag::Wire { x0, y0, cur_x, cur_y, .. } = active_drag {
                        path {
                            d: "{build_node_wire_path(x0, y0, cur_x, cur_y)}",
                            fill: "none",
                            stroke: "var(--cw-accent-primary)",
                            stroke_width: "2.5",
                            stroke_dasharray: "6 4",
                        }
                    }
                }

                for (n_idx, node) in cur_nodes.iter().enumerate() {
                    {
                        let nid = node.id.clone();
                        let nid_click = node.id.clone();
                        let nid_touch = node.id.clone();
                        let is_sel = sel_ids.iter().any(|s| s == &node.id);
                        let rgb = track_color_rgb(&node.accent_hex);
                        let nx = node.x;
                        let ny = node.y;
                        let n_title = node.title.clone();
                        let n_cat = node.category.clone();
                        let inputs = node.inputs.clone();
                        let outputs = node.outputs.clone();
                        let node_clone = node.clone();

                        rsx! {
                            div {
                                key: "{nid}",
                                "data-selected": "{is_sel}",
                                class: "cw-graph-node",
                                style: "left:{nx:.1}px;top:{ny:.1}px;width:{NODE_WIDTH:.0}px;",
                                onmousedown: move |evt| {
                                    evt.stop_propagation();
                                    evt.prevent_default();
                                    let c = evt.data().client_coordinates();
                                    begin_node_drag(n_idx, nid_click.clone(), c.x, c.y, evt.modifiers().shift());
                                },
                                ontouchstart: move |evt| {
                                    if let Some(t) = evt.data().touches().first() {
                                        evt.stop_propagation();
                                        evt.prevent_default();
                                        let c = t.client_coordinates();
                                        begin_node_drag(n_idx, nid_touch.clone(), c.x, c.y, false);
                                    }
                                },

                                div {
                                    class: "cw-graph-node-hdr",
                                    style: "background:linear-gradient(90deg, rgba({rgb},0.38), rgba({rgb},0.12));\
                                            border-bottom:1px solid rgba({rgb},0.42);",
                                    span { class: "cw-text-xs cw-text-fg cw-truncate", style: "font-weight:700;", "{n_title}" }
                                    span { class: "cw-mono cw-text-muted", style: "font-size:10px;", "{n_cat}" }
                                }

                                div {
                                    class: "cw-graph-node-body",
                                    for inp in inputs {
                                        div {
                                            key: "in-{inp.id}",
                                            class: "cw-graph-port-row cw-port-in",
                                            span {
                                                aria_label: "Input port {inp.label}",
                                                class: "cw-graph-socket",
                                                style: "border-color:rgb({rgb});",
                                            }
                                            span { class: "cw-text-xs cw-text-fg", "{inp.label}" }
                                            span { class: "cw-mono cw-text-subtle", style: "font-size:10px;margin-left:auto;", "{inp.data_type}" }
                                        }
                                    }
                                    for outp in outputs {
                                        {
                                            let pid = outp.id.clone();
                                            let pid_touch = outp.id.clone();
                                            let from_nid = node_clone.id.clone();
                                            let from_nid_touch = node_clone.id.clone();
                                            let (px0, py0) = node_clone
                                                .output_port_coords(&outp.id)
                                                .unwrap_or((nx + NODE_WIDTH, ny + 44.0));
                                            rsx! {
                                                div {
                                                    key: "out-{outp.id}",
                                                    class: "cw-graph-port-row cw-port-out",
                                                    span { class: "cw-mono cw-text-subtle", style: "font-size:10px;", "{outp.data_type}" }
                                                    span { class: "cw-text-xs cw-text-fg", style: "margin-left:auto;", "{outp.label}" }
                                                    span {
                                                        aria_label: "Output port {outp.label}",
                                                        title: "Drag from output socket to an input socket to connect",
                                                        class: "cw-graph-socket cw-socket-out",
                                                        style: "background:rgb({rgb});border-color:#ffffff;",
                                                        onmousedown: move |evt| {
                                                            evt.stop_propagation();
                                                            evt.prevent_default();
                                                            refresh_shell_orig();
                                                            drag.set(GraphDrag::Wire {
                                                                from_node: from_nid.clone(),
                                                                from_port: pid.clone(),
                                                                x0: px0,
                                                                y0: py0,
                                                                cur_x: px0 + 16.0,
                                                                cur_y: py0,
                                                            });
                                                        },
                                                        ontouchstart: move |evt| {
                                                            evt.stop_propagation();
                                                            evt.prevent_default();
                                                            refresh_shell_orig();
                                                            drag.set(GraphDrag::Wire {
                                                                from_node: from_nid_touch.clone(),
                                                                from_port: pid_touch.clone(),
                                                                x0: px0,
                                                                y0: py0,
                                                                cur_x: px0 + 16.0,
                                                                cur_y: py0,
                                                            });
                                                        },
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            div {
                class: "cw-canvas-hud",
                onmousedown: move |evt| evt.stop_propagation(),
                ontouchstart: move |evt| evt.stop_propagation(),
                IconButton {
                    size: ControlSize::Sm,
                    variant: ButtonVariant::Subtle,
                    label: "Zoom out graph".to_string(),
                    icon: IconName::Minus,
                    onclick: move |_| zoom.set((zoom() - 0.15).clamp(0.3, 2.2)),
                }
                span {
                    class: "cw-mono cw-text-xs cw-text-fg",
                    style: "min-width:44px;text-align:center;font-weight:700;",
                    "{(z * 100.0).round() as i32}%"
                }
                IconButton {
                    size: ControlSize::Sm,
                    variant: ButtonVariant::Subtle,
                    label: "Zoom in graph".to_string(),
                    icon: IconName::Plus,
                    onclick: move |_| zoom.set((zoom() + 0.15).clamp(0.3, 2.2)),
                }
                IconButton {
                    size: ControlSize::Sm,
                    variant: ButtonVariant::Subtle,
                    label: "Reset graph view".to_string(),
                    icon: IconName::RotateCcw,
                    onclick: move |_| {
                        pan.set((0.0, 0.0));
                        zoom.set(fit_zoom());
                    },
                }
            }
        }
    }
}
