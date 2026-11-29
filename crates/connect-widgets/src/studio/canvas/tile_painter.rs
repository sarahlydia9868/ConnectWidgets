use std::collections::VecDeque;
use std::rc::Rc;

use dioxus::prelude::*;

use crate::inputs::{Button, ButtonVariant, ColorSwatchPopover, ControlSize, ToggleSwitch};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum PaintTool {
    #[default]
    Brush,
    Eraser,
    FillBucket,
    Eyedropper,
}

impl PaintTool {
    pub const ALL: [Self; 4] = [
        Self::Brush,
        Self::Eraser,
        Self::FillBucket,
        Self::Eyedropper,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Brush => "Brush",
            Self::Eraser => "Erase",
            Self::FillBucket => "Fill",
            Self::Eyedropper => "Pick",
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TileGridModel {
    pub cols: usize,
    pub rows: usize,
    pub cells: Vec<Option<String>>,
}

impl TileGridModel {
    pub fn new(cols: usize, rows: usize) -> Self {
        let c = cols.clamp(2, 32);
        let r = rows.clamp(2, 32);
        Self {
            cols: c,
            rows: r,
            cells: vec![None; c * r],
        }
    }

    pub fn get(&self, col: usize, row: usize) -> Option<&str> {
        if col < self.cols && row < self.rows {
            self.cells[row * self.cols + col].as_deref()
        } else {
            None
        }
    }

    pub fn set(&mut self, col: usize, row: usize, hex: Option<String>) {
        if col < self.cols && row < self.rows {
            self.cells[row * self.cols + col] = hex;
        }
    }

    pub fn clear(&mut self) {
        for cell in &mut self.cells {
            *cell = None;
        }
    }
}

/// Paints `(col, row)` and optional horizontal/vertical mirror counterparts.
pub fn paint_tile_cell(
    model: &mut TileGridModel,
    col: usize,
    row: usize,
    color: Option<&str>,
    mirror_x: bool,
    mirror_y: bool,
) {
    let val = color.map(ToString::to_string);
    model.set(col, row, val.clone());
    if mirror_x && col < model.cols {
        model.set(model.cols - 1 - col, row, val.clone());
    }
    if mirror_y && row < model.rows {
        model.set(col, model.rows - 1 - row, val.clone());
    }
    if mirror_x && mirror_y && col < model.cols && row < model.rows {
        model.set(model.cols - 1 - col, model.rows - 1 - row, val);
    }
}

/// Breadth-first flood fill replacing contiguous matching cells starting at `(start_c, start_r)`.
pub fn flood_fill_tile_grid(
    model: &mut TileGridModel,
    start_c: usize,
    start_r: usize,
    fill_hex: Option<&str>,
) {
    if start_c >= model.cols || start_r >= model.rows {
        return;
    }
    let target: Option<String> = model.get(start_c, start_r).map(ToString::to_string);
    let replacement: Option<String> = fill_hex.map(ToString::to_string);
    if target == replacement {
        return;
    }

    let mut queue = VecDeque::new();
    queue.push_back((start_c, start_r));
    while let Some((c, r)) = queue.pop_front() {
        if model.get(c, r).map(ToString::to_string) != target {
            continue;
        }
        model.set(c, r, replacement.clone());
        if c > 0 {
            queue.push_back((c - 1, r));
        }
        if c + 1 < model.cols {
            queue.push_back((c + 1, r));
        }
        if r > 0 {
            queue.push_back((c, r - 1));
        }
        if r + 1 < model.rows {
            queue.push_back((c, r + 1));
        }
    }
}

#[component]
pub fn TileGridEditor(
    model: TileGridModel,
    #[props(default)] on_change: Option<EventHandler<TileGridModel>>,
) -> Element {
    let mut prev_prop = use_signal(|| model.clone());
    let mut live = use_signal(|| model.clone());
    let mut tool = use_signal(PaintTool::default);
    let mut brush_hex = use_signal(|| "#38bdf8".to_string());
    let mut mirror_x = use_signal(|| true);
    let mut mirror_y = use_signal(|| false);
    let mut painting = use_signal(|| false);
    let mut board_el: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let mut board_rect: Signal<Option<(f64, f64, f64, f64)>> = use_signal(|| None);

    if *prev_prop.peek() != model {
        prev_prop.set(model.clone());
        live.set(model);
    }

    let emit = move |mut sig: Signal<TileGridModel>, next: TileGridModel| {
        sig.set(next.clone());
        if let Some(cb) = &on_change {
            cb.call(next);
        }
    };

    let apply_at = move |c: usize,
                         r: usize,
                         cur_tool: PaintTool,
                         mut b_sig: Signal<String>,
                         mut t_sig: Signal<PaintTool>| {
        let mut snap = live.read().clone();
        match cur_tool {
            PaintTool::Brush => {
                let hex = b_sig();
                paint_tile_cell(&mut snap, c, r, Some(&hex), mirror_x(), mirror_y());
                emit(live, snap);
            }
            PaintTool::Eraser => {
                paint_tile_cell(&mut snap, c, r, None, mirror_x(), mirror_y());
                emit(live, snap);
            }
            PaintTool::FillBucket => {
                let hex = b_sig();
                flood_fill_tile_grid(&mut snap, c, r, Some(&hex));
                emit(live, snap);
            }
            PaintTool::Eyedropper => {
                if let Some(picked) = snap.get(c, r) {
                    b_sig.set(picked.to_string());
                    t_sig.set(PaintTool::Brush);
                }
            }
        }
    };

    let grid = live.read().clone();
    let cols = grid.cols;
    let rows = grid.rows;
    let active_tool = tool();
    let palette = ["#38bdf8", "#6366f1", "#a855f7", "#ec4899", "#10b981", "#f59e0b", "#f8fafc"];

    rsx! {
        div {
            class: "cw-tile-editor",
            onmouseup: move |_| painting.set(false),
            onmouseleave: move |_| painting.set(false),
            div {
                class: "cw-row-between",
                style: "flex-wrap:wrap;gap:10px;",
                div {
                    class: "cw-row-wrap",
                    style: "gap:5px;",
                    for t in PaintTool::ALL {
                        Button {
                            key: "{t.label()}",
                            size: ControlSize::Sm,
                            variant: if active_tool == t {
                                ButtonVariant::Accent
                            } else {
                                ButtonVariant::Standard
                            },
                            onclick: move |_| tool.set(t),
                            "{t.label()}"
                        }
                    }
                }
                div {
                    class: "cw-row-wrap",
                    style: "gap:12px;",
                    ToggleSwitch {
                        small: true,
                        checked: mirror_x(),
                        on_toggle: move |v| mirror_x.set(v),
                        on_label: Some("Mirror X".to_string()),
                        off_label: Some("Mirror X".to_string()),
                    }
                    ToggleSwitch {
                        small: true,
                        checked: mirror_y(),
                        on_toggle: move |v| mirror_y.set(v),
                        on_label: Some("Mirror Y".to_string()),
                        off_label: Some("Mirror Y".to_string()),
                    }
                    Button {
                        size: ControlSize::Sm,
                        variant: ButtonVariant::Subtle,
                        onclick: move |_| {
                            let mut snap = live.read().clone();
                            snap.clear();
                            emit(live, snap);
                        },
                        "Clear"
                    }
                }
            }

            div {
                class: "cw-row-between",
                style: "flex-wrap:wrap;gap:14px;",
                div {
                    class: "cw-row-wrap",
                    style: "gap:7px;",
                    ColorSwatchPopover {
                        value_hex: brush_hex(),
                        size_px: 26,
                        label: "Active pixel brush color".to_string(),
                        on_change: move |h| brush_hex.set(h),
                    }
                    for sw in palette {
                        button {
                            key: "{sw}",
                            r#type: "button",
                            aria_label: "Brush swatch {sw}",
                            style: "width:22px;height:22px;border-radius:6px;background:{sw};\
                                    border:1.5px solid rgba(255,255,255,0.3);cursor:pointer;",
                            onclick: move |_| {
                                brush_hex.set(sw.to_string());
                                if tool() == PaintTool::Eraser {
                                    tool.set(PaintTool::Brush);
                                }
                            },
                        }
                    }
                }
                span { class: "cw-mono cw-text-xs cw-text-muted", "{cols}×{rows} Grid" }
            }

            div {
                role: "grid",
                aria_label: "Pixel tilemap canvas",
                class: "cw-tile-board",
                style: "grid-template-columns:repeat({cols}, minmax(0, 1fr));touch-action:none;",
                onmounted: move |evt| board_el.set(Some(evt.data())),
                ontouchstart: move |evt| {
                    if let Some(t) = evt.data().touches().first() {
                        evt.prevent_default();
                        let pt = t.client_coordinates();
                        painting.set(true);
                        spawn(async move {
                            if let Some(el) = board_el() {
                                if let Ok(r) = el.get_client_rect().await {
                                    let w = r.size.width.max(1.0);
                                    let h = r.size.height.max(1.0);
                                    board_rect.set(Some((r.origin.x, r.origin.y, w, h)));
                                    let c_idx = ((((pt.x - r.origin.x) / w) * cols as f64).floor() as isize)
                                        .clamp(0, cols.saturating_sub(1) as isize) as usize;
                                    let r_idx = ((((pt.y - r.origin.y) / h) * rows as f64).floor() as isize)
                                        .clamp(0, rows.saturating_sub(1) as isize) as usize;
                                    apply_at(c_idx, r_idx, active_tool, brush_hex, tool);
                                }
                            }
                        });
                    }
                },
                ontouchmove: move |evt| {
                    if painting() && matches!(active_tool, PaintTool::Brush | PaintTool::Eraser) {
                        if let (Some((ox, oy, w, h)), Some(t)) = (board_rect(), evt.data().touches().first()) {
                            evt.prevent_default();
                            let pt = t.client_coordinates();
                            let c_idx = ((((pt.x - ox) / w.max(1.0)) * cols as f64).floor() as isize)
                                .clamp(0, cols.saturating_sub(1) as isize) as usize;
                            let r_idx = ((((pt.y - oy) / h.max(1.0)) * rows as f64).floor() as isize)
                                .clamp(0, rows.saturating_sub(1) as isize) as usize;
                            apply_at(c_idx, r_idx, active_tool, brush_hex, tool);
                        }
                    }
                },
                ontouchend: move |_| painting.set(false),
                ontouchcancel: move |_| painting.set(false),
                for r in 0..rows {
                    for c in 0..cols {
                        {
                            let cell_hex = grid.get(c, r).map(ToString::to_string);
                            let bg = cell_hex
                                .as_deref()
                                .map(|h| format!("background:{h};"))
                                .unwrap_or_default();
                            rsx! {
                                div {
                                    key: "{r}-{c}",
                                    role: "gridcell",
                                    class: "cw-tile-cell",
                                    style: "{bg}",
                                    onmousedown: move |evt| {
                                        evt.prevent_default();
                                        painting.set(true);
                                        apply_at(c, r, active_tool, brush_hex, tool);
                                    },
                                    onmouseenter: move |evt| {
                                        if painting() && !evt.data().held_buttons().is_empty()
                                            && matches!(active_tool, PaintTool::Brush | PaintTool::Eraser)
                                        {
                                            apply_at(c, r, active_tool, brush_hex, tool);
                                        }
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
