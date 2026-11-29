pub(super) const NODE_WIDTH: f64 = 186.0;
pub(super) const NODE_HEADER_H: f64 = 32.0;
pub(super) const PORT_ROW_H: f64 = 24.0;
pub(super) const PORT_TOP_PAD: f64 = 8.0;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct GraphPort {
    pub id: String,
    pub label: String,
    pub data_type: String,
}

impl GraphPort {
    pub fn new(
        id: impl Into<String>,
        label: impl Into<String>,
        data_type: impl Into<String>,
    ) -> Self {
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
