use std::rc::Rc;

use dioxus::prelude::*;

use crate::icons::IconName;
use crate::inputs::{ButtonVariant, ControlSize, IconButton};
use crate::studio::timeline::track_color_rgb;

const NODE_WIDTH: f64 = 186.0;
const NODE_HEADER_H: f64 = 32.0;
const PORT_ROW_H: f64 = 24.0;
const PORT_TOP_PAD: f64 = 8.0;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct GraphPort {
    pub id: String,
    pub label: String,
    pub data_type: String,
}

impl GraphPort {
    pub fn new(id: impl Into<String>, label: impl Into<String>, data_type: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            data_type: data_type.into(),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct GraphNode {
    pub id: String,
    pub title: String,
    pub category: String,
    pub accent_hex: String,
    pub x: f64,
    pub y: f64,
    pub inputs: Vec<GraphPort>,
    pub outputs: Vec<GraphPort>,
}

impl GraphNode {
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        accent_hex: impl Into<String>,
        x: f64,
        y: f64,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            category: "Shader".to_string(),
            accent_hex: accent_hex.into(),
            x,
            y,
            inputs: Vec::new(),
            outputs: Vec::new(),
        }
    }

    pub fn with_category(mut self, category: impl Into<String>) -> Self {
        self.category = category.into();
        self
    }

    pub fn with_inputs(mut self, inputs: Vec<GraphPort>) -> Self {
        self.inputs = inputs;
        self
    }

    pub fn with_outputs(mut self, outputs: Vec<GraphPort>) -> Self {
        self.outputs = outputs;
        self
    }

    pub fn input_port_coords(&self, port_id: &str) -> Option<(f64, f64)> {
        let idx = self.inputs.iter().position(|p| p.id == port_id)?;
        let y = self.y + NODE_HEADER_H + PORT_TOP_PAD + (idx as f64 + 0.5) * PORT_ROW_H;
        Some((self.x, y))
    }

    pub fn output_port_coords(&self, port_id: &str) -> Option<(f64, f64)> {
        let in_offset = self.inputs.len() as f64 * PORT_ROW_H;
        let idx = self.outputs.iter().position(|p| p.id == port_id)?;
        let y = self.y + NODE_HEADER_H + PORT_TOP_PAD + in_offset + (idx as f64 + 0.5) * PORT_ROW_H;
        Some((self.x + NODE_WIDTH, y))
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct GraphEdge {
    pub id: String,
    pub from_node: String,
    pub from_port: String,
    pub to_node: String,
    pub to_port: String,
}

impl GraphEdge {
    pub fn new(
        id: impl Into<String>,
        from_node: impl Into<String>,
        from_port: impl Into<String>,
        to_node: impl Into<String>,
        to_port: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            from_node: from_node.into(),
            from_port: from_port.into(),
            to_node: to_node.into(),
            to_port: to_port.into(),
        }
    }
}

pub fn build_node_wire_path(x0: f64, y0: f64, x1: f64, y1: f64) -> String {
    let span = ((x1 - x0).abs() * 0.5).clamp(44.0, 180.0);
    format!(
        "M {x0:.1} {y0:.1} C {:.1} {y0:.1}, {:.1} {y1:.1}, {x1:.1} {y1:.1}",
        x0 + span,
        x1 - span
    )
}

#[derive(Clone, PartialEq)]
enum GraphDrag {
    Idle,
    Pan {
        start_cx: f64,
        start_cy: f64,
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
                    let cur_z = zoom().max(0.25);
                    match drag() {
                        GraphDrag::Idle => {}
                        GraphDrag::Pan { start_cx, start_cy, orig_pan } => {
                            pan.set((orig_pan.0 + (c.x - start_cx), orig_pan.1 + (c.y - start_cy)));
                        }
                        GraphDrag::MoveNodes { start_cx, start_cy, origins } => {
                            let dx = (c.x - start_cx) / cur_z;
                            let dy = (c.y - start_cy) / cur_z;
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
                            let gx = (c.x - sox - p_x) / cur_z;
                            let gy = (c.y - soy - p_y) / cur_z;
                            drag.set(GraphDrag::Wire {
                                from_node,
                                from_port,
                                x0,
                                y0,
                                cur_x: gx,
                                cur_y: gy,
                            });
                        }
                    }
                },
                onmouseup: move |evt| {
                    if let GraphDrag::Wire { from_node, from_port, .. } = drag() {
                        let c = evt.data().client_coordinates();
                        let (sox, soy) = shell_orig();
                        let (p_x, p_y) = pan();
                        let cur_z = zoom().max(0.25);
                        let gx = (c.x - sox - p_x) / cur_z;
                        let gy = (c.y - soy - p_y) / cur_z;
                        let snapshot = live_nodes.read().clone();
                        let mut target_hit: Option<(String, String)> = None;
                        for nd in &snapshot {
                            if nd.id == from_node {
                                continue;
                            }
                            for inp in &nd.inputs {
                                if let Some((ix, iy)) = nd.input_port_coords(&inp.id) {
                                    if (gx - ix).hypot(gy - iy) <= 18.0 {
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
                spawn(async move {
                    if let Ok(r) = rc.get_client_rect().await {
                        shell_orig.set((r.origin.x, r.origin.y));
                    }
                });
            },
            onmouseenter: move |_| {
                spawn(async move {
                    if let Some(el) = shell_el() {
                        if let Ok(r) = el.get_client_rect().await {
                            shell_orig.set((r.origin.x, r.origin.y));
                        }
                    }
                });
            },
            onmousedown: move |evt| {
                evt.prevent_default();
                live_sel.set(Vec::new());
                if let Some(cb) = &on_select_nodes {
                    cb.call(Vec::new());
                }
                let c = evt.data().client_coordinates();
                drag.set(GraphDrag::Pan {
                    start_cx: c.x,
                    start_cy: c.y,
                    orig_pan: pan(),
                });
            },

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
                                    let shift = evt.modifiers().shift();
                                    let mut next_sel = live_sel.read().clone();
                                    if shift {
                                        if let Some(pos) = next_sel.iter().position(|x| x == &nid_click) {
                                            next_sel.remove(pos);
                                        } else {
                                            next_sel.push(nid_click.clone());
                                        }
                                    } else if !next_sel.iter().any(|x| x == &nid_click) {
                                        next_sel = vec![nid_click.clone()];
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
                                    let c = evt.data().client_coordinates();
                                    drag.set(GraphDrag::MoveNodes {
                                        start_cx: c.x,
                                        start_cy: c.y,
                                        origins,
                                    });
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
                                            let from_nid = node_clone.id.clone();
                                            let (px0, py0) = node_clone.output_port_coords(&outp.id).unwrap_or((nx + NODE_WIDTH, ny + 44.0));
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
                                                            drag.set(GraphDrag::Wire {
                                                                from_node: from_nid.clone(),
                                                                from_port: pid.clone(),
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
                IconButton {
                    size: ControlSize::Sm,
                    variant: ButtonVariant::Subtle,
                    label: "Zoom out graph".to_string(),
                    icon: IconName::Minus,
                    onclick: move |_| zoom.set((zoom() - 0.15).clamp(0.45, 2.0)),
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
                    onclick: move |_| zoom.set((zoom() + 0.15).clamp(0.45, 2.0)),
                }
                IconButton {
                    size: ControlSize::Sm,
                    variant: ButtonVariant::Subtle,
                    label: "Reset graph view".to_string(),
                    icon: IconName::RotateCcw,
                    onclick: move |_| {
                        pan.set((0.0, 0.0));
                        zoom.set(1.0);
                    },
                }
            }
        }
    }
}
