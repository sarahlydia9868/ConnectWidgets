use connect_widgets::{
    CurveKeyframe, GraphEdge, GraphNode, GraphPort, KeyframeCurveEditor, KeyframeEasing,
    NodeGraphEditor, OnionSkinRange, OnionSkinRangeBar,
};
use dioxus::prelude::*;

use crate::sample_card::ControlSampleCard;

#[component]
pub fn NodeStudioDemoSection() -> Element {
    let mut onion = use_signal(OnionSkinRange::default);
    let mut curve_ph = use_signal(|| 2.8_f64);
    let mut curve_kfs = use_signal(|| {
        vec![
            CurveKeyframe::new("kf-0", 0.0, 12.0).with_easing(KeyframeEasing::Ease),
            CurveKeyframe::new("kf-1", 2.4, 86.0).with_easing(KeyframeEasing::Ease),
            CurveKeyframe::new("kf-2", 5.2, 34.0).with_easing(KeyframeEasing::Hold),
            CurveKeyframe::new("kf-3", 8.0, 94.0).with_easing(KeyframeEasing::Linear),
        ]
    });
    let mut selected_nodes = use_signal(|| vec!["mix-node".to_string()]);
    let mut nodes = use_signal(|| {
        vec![
            GraphNode::new("osc-node", "Time Oscillator", "#38bdf8", 34.0, 56.0)
                .with_category("Generator")
                .with_outputs(vec![
                    GraphPort::new("phase", "Phase", "f32"),
                    GraphPort::new("wave", "Sine", "f32"),
                ]),
            GraphNode::new("tex-node", "Sprite Sampler", "#a855f7", 34.0, 206.0)
                .with_category("Texture")
                .with_inputs(vec![GraphPort::new("uv", "UV", "vec2")])
                .with_outputs(vec![GraphPort::new("rgba", "Color", "rgba")]),
            GraphNode::new("mix-node", "Glow Tint Mix", "#f59e0b", 286.0, 112.0)
                .with_category("Shader")
                .with_inputs(vec![
                    GraphPort::new("factor", "Factor", "f32"),
                    GraphPort::new("base", "Base", "rgba"),
                ])
                .with_outputs(vec![GraphPort::new("shaded", "Result", "rgba")]),
            GraphNode::new("out-node", "Stage Composite", "#10b981", 536.0, 128.0)
                .with_category("Output")
                .with_inputs(vec![GraphPort::new("surface", "Surface", "rgba")]),
        ]
    });
    let mut edges = use_signal(|| {
        vec![
            GraphEdge::new("e1", "osc-node", "wave", "mix-node", "factor"),
            GraphEdge::new("e2", "tex-node", "rgba", "mix-node", "base"),
            GraphEdge::new("e3", "mix-node", "shaded", "out-node", "surface"),
        ]
    });

    rsx! {
        ControlSampleCard {
            full_span: true,
            title: "NodeGraphEditor & OnionSkinRangeBar (Visual Shader / State Graph)".to_string(),
            description: "Drag nodes (Shift+Click for multi-node move), drag from any right-hand output socket to an input socket to wire cubic-Bézier connections, click a wire to disconnect, or pan/zoom the graph.".to_string(),
            code: "NodeGraphEditor {\n    nodes: nodes(),\n    edges: edges(),\n    selected_node_ids: selected_nodes(),\n    on_change_nodes: Some(EventHandler::new(move |n| nodes.set(n))),\n    on_change_edges: Some(EventHandler::new(move |e| edges.set(e))),\n}".to_string(),
            div {
                class: "cw-stack-md cw-w-full",
                OnionSkinRangeBar {
                    value: onion(),
                    on_change: Some(EventHandler::new(move |next| onion.set(next))),
                }
                NodeGraphEditor {
                    nodes: nodes(),
                    edges: edges(),
                    selected_node_ids: selected_nodes(),
                    on_change_nodes: Some(EventHandler::new(move |n| nodes.set(n))),
                    on_change_edges: Some(EventHandler::new(move |e| edges.set(e))),
                    on_select_nodes: Some(EventHandler::new(move |s| selected_nodes.set(s))),
                }
            }
        }

        ControlSampleCard {
            full_span: true,
            title: "KeyframeCurveEditor (2D Time-vs-Value Interpolation Graph)".to_string(),
            description: "Drag keyframe diamonds in 2D (time & value), switch segment interpolation between Linear, Smoothstep Ease, and Step Hold, double-click to add keyframes, or drag the plot to scrub the live evaluated f(t) dot.".to_string(),
            code: "KeyframeCurveEditor {\n    label: \"Glow Intensity Curve\".into(),\n    unit: \"%\".into(),\n    duration_secs: 8.0,\n    playhead_time: curve_ph(),\n    keyframes: curve_kfs(),\n    on_change: Some(EventHandler::new(move |next| curve_kfs.set(next))),\n}".to_string(),
            KeyframeCurveEditor {
                label: "Shader Glow Intensity".to_string(),
                unit: "%".to_string(),
                duration_secs: 8.0,
                value_range: (0.0, 100.0),
                playhead_time: curve_ph(),
                keyframes: curve_kfs(),
                on_change: Some(EventHandler::new(move |next| curve_kfs.set(next))),
                on_scrub_playhead: Some(EventHandler::new(move |t| curve_ph.set(t))),
            }
        }
    }
}
