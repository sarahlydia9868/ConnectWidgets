use dioxus::prelude::*;

use crate::icons::{Icon, IconName};
use crate::inputs::{ComboBox, SelectOption, Slider};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum BlendMode {
    #[default]
    Normal,
    Multiply,
    Screen,
    Overlay,
    ColorDodge,
    Difference,
}

impl BlendMode {
    pub const ALL: [Self; 6] = [
        Self::Normal,
        Self::Multiply,
        Self::Screen,
        Self::Overlay,
        Self::ColorDodge,
        Self::Difference,
    ];

    pub const fn as_id(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Multiply => "multiply",
            Self::Screen => "screen",
            Self::Overlay => "overlay",
            Self::ColorDodge => "color-dodge",
            Self::Difference => "difference",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Multiply => "Multiply",
            Self::Screen => "Screen",
            Self::Overlay => "Overlay",
            Self::ColorDodge => "Color Dodge",
            Self::Difference => "Difference",
        }
    }

    pub fn from_id(id: &str) -> Self {
        match id {
            "multiply" => Self::Multiply,
            "screen" => Self::Screen,
            "overlay" => Self::Overlay,
            "color-dodge" => Self::ColorDodge,
            "difference" => Self::Difference,
            _ => Self::Normal,
        }
    }

    pub const fn css_mix_blend_mode(self) -> &'static str {
        self.as_id()
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct LayerStackEntry {
    pub id: String,
    pub name: String,
    pub tint_hex: String,
    pub blend_mode: BlendMode,
    pub opacity_pct: f64,
    pub visible: bool,
    pub locked: bool,
}

impl LayerStackEntry {
    pub fn new(id: impl Into<String>, name: impl Into<String>, tint_hex: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            tint_hex: tint_hex.into(),
            blend_mode: BlendMode::Normal,
            opacity_pct: 100.0,
            visible: true,
            locked: false,
        }
    }

    pub fn with_blend(mut self, blend_mode: BlendMode) -> Self {
        self.blend_mode = blend_mode;
        self
    }

    pub fn with_opacity(mut self, pct: f64) -> Self {
        self.opacity_pct = pct.clamp(0.0, 100.0);
        self
    }
}

#[component]
pub fn LayerStackPanel(
    layers: Vec<LayerStackEntry>,
    #[props(default)] selected_id: Option<String>,
    #[props(default)] on_select: Option<EventHandler<String>>,
    #[props(default)] on_change: Option<EventHandler<Vec<LayerStackEntry>>>,
) -> Element {
    let mut prev_prop = use_signal(|| layers.clone());
    let mut live_layers = use_signal(|| layers.clone());
    let mut prev_sel = use_signal(|| selected_id.clone());
    let mut live_sel = use_signal(|| {
        selected_id
            .clone()
            .or_else(|| layers.first().map(|l| l.id.clone()))
    });

    if *prev_prop.peek() != layers {
        prev_prop.set(layers.clone());
        live_layers.set(layers);
    }
    if *prev_sel.peek() != selected_id {
        prev_sel.set(selected_id.clone());
        if selected_id.is_some() {
            live_sel.set(selected_id);
        }
    }

    let emit = move |mut sig: Signal<Vec<LayerStackEntry>>, next: Vec<LayerStackEntry>| {
        sig.set(next.clone());
        if let Some(cb) = &on_change {
            cb.call(next);
        }
    };

    let list = live_layers.read().clone();
    let cur_sel = live_sel();
    let active_entry = cur_sel
        .as_deref()
        .and_then(|sid| list.iter().find(|l| l.id == sid).cloned());
    let blend_opts: Vec<SelectOption> = BlendMode::ALL
        .iter()
        .map(|m| SelectOption::new(m.as_id(), m.label()))
        .collect();
    let total = list.len();

    rsx! {
        div {
            class: "cw-layer-stack",
            if let Some(active) = active_entry {
                {
                    let aid_b = active.id.clone();
                    let aid_o = active.id.clone();
                    rsx! {
                        div {
                            class: "cw-layer-header",
                            div {
                                style: "min-width:155px;flex:1 1 0%;",
                                ComboBox {
                                    label: Some("Blend Mode".to_string()),
                                    options: blend_opts,
                                    value: active.blend_mode.as_id().to_string(),
                                    on_change: move |val: String| {
                                        let mut next = live_layers.read().clone();
                                        if let Some(it) = next.iter_mut().find(|l| l.id == aid_b) {
                                            it.blend_mode = BlendMode::from_id(&val);
                                        }
                                        emit(live_layers, next);
                                    },
                                }
                            }
                            div {
                                style: "min-width:165px;flex:1 1 0%;",
                                Slider {
                                    label: Some("Layer Opacity".to_string()),
                                    value_label: Some(format!("{:.0}%", active.opacity_pct)),
                                    min: 0.0,
                                    max: 100.0,
                                    value: active.opacity_pct,
                                    on_change: move |v: f64| {
                                        let mut next = live_layers.read().clone();
                                        if let Some(it) = next.iter_mut().find(|l| l.id == aid_o) {
                                            it.opacity_pct = v.clamp(0.0, 100.0);
                                        }
                                        emit(live_layers, next);
                                    },
                                }
                            }
                        }
                    }
                }
            }

            div {
                class: "cw-stack-xs",
                for (idx, layer) in list.iter().enumerate() {
                    {
                        let lid = layer.id.clone();
                        let sel_id = layer.id.clone();
                        let vis_id = layer.id.clone();
                        let lck_id = layer.id.clone();
                        let is_sel = cur_sel.as_deref() == Some(layer.id.as_str());
                        let is_vis = layer.visible;
                        let is_lck = layer.locked;
                        rsx! {
                            div {
                                key: "{lid}",
                                "data-selected": "{is_sel}",
                                "data-muted": "{!is_vis}",
                                class: "cw-layer-row",
                                onclick: move |_| {
                                    live_sel.set(Some(sel_id.clone()));
                                    if let Some(cb) = &on_select {
                                        cb.call(sel_id.clone());
                                    }
                                },
                                div {
                                    class: "cw-row cw-truncate",
                                    style: "gap:9px;min-width:0;",
                                    span {
                                        style: "width:12px;height:12px;border-radius:4px;background:{layer.tint_hex};flex-shrink:0;",
                                    }
                                    span { class: "cw-text-xs cw-text-fg cw-truncate", style: "font-weight:700;", "{layer.name}" }
                                    span {
                                        class: "cw-mono cw-text-muted",
                                        style: "font-size:10px;padding:1px 6px;border-radius:6px;background:var(--cw-bg-input);",
                                        "{layer.blend_mode.label()} · {layer.opacity_pct:.0}%"
                                    }
                                }
                                div {
                                    class: "cw-row",
                                    style: "gap:3px;flex-shrink:0;",
                                    onclick: move |evt| evt.stop_propagation(),
                                    button {
                                        r#type: "button",
                                        aria_label: "Move layer up",
                                        disabled: idx == 0,
                                        class: "cw-tl-state-btn",
                                        onclick: move |_| {
                                            if idx > 0 {
                                                let mut next = live_layers.read().clone();
                                                next.swap(idx, idx - 1);
                                                emit(live_layers, next);
                                            }
                                        },
                                        Icon { name: IconName::ChevronUp, size: 12 }
                                    }
                                    button {
                                        r#type: "button",
                                        aria_label: "Move layer down",
                                        disabled: idx + 1 >= total,
                                        class: "cw-tl-state-btn",
                                        onclick: move |_| {
                                            let mut next = live_layers.read().clone();
                                            if idx + 1 < next.len() {
                                                next.swap(idx, idx + 1);
                                                emit(live_layers, next);
                                            }
                                        },
                                        Icon { name: IconName::ChevronDown, size: 12 }
                                    }
                                    button {
                                        r#type: "button",
                                        aria_label: "Toggle layer visibility",
                                        "data-active": "{is_vis}",
                                        class: "cw-tl-state-btn",
                                        onclick: move |_| {
                                            let mut next = live_layers.read().clone();
                                            if let Some(it) = next.iter_mut().find(|l| l.id == vis_id) {
                                                it.visible = !it.visible;
                                            }
                                            emit(live_layers, next);
                                        },
                                        Icon { name: if is_vis { IconName::Eye } else { IconName::EyeOff }, size: 13 }
                                    }
                                    button {
                                        r#type: "button",
                                        aria_label: "Toggle layer lock",
                                        "data-active": "{is_lck}",
                                        class: "cw-tl-state-btn",
                                        onclick: move |_| {
                                            let mut next = live_layers.read().clone();
                                            if let Some(it) = next.iter_mut().find(|l| l.id == lck_id) {
                                                it.locked = !it.locked;
                                            }
                                            emit(live_layers, next);
                                        },
                                        Icon { name: if is_lck { IconName::Lock } else { IconName::Unlock }, size: 12 }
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
