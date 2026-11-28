use dioxus::prelude::*;

use super::inspector::ScrubNumberInput;
use crate::icons::{Icon, IconName};
use crate::inputs::{Button, ButtonVariant, ControlSize};
use crate::studio::timeline::track_color_rgb;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct AssetTile {
    pub id: String,
    pub name: String,
    pub category: Option<String>,
    pub dimensions: Option<(u32, u32)>,
    pub image_src: Option<String>,
    pub accent_hex: String,
}

impl AssetTile {
    pub fn new(id: impl Into<String>, name: impl Into<String>, accent_hex: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            category: None,
            dimensions: None,
            image_src: None,
            accent_hex: accent_hex.into(),
        }
    }

    pub fn with_category(mut self, cat: impl Into<String>) -> Self {
        self.category = Some(cat.into());
        self
    }

    pub fn with_dimensions(mut self, w: u32, h: u32) -> Self {
        self.dimensions = Some((w, h));
        self
    }

    pub fn with_image(mut self, src: impl Into<String>) -> Self {
        self.image_src = Some(src.into());
        self
    }
}

pub fn filter_asset_tiles(
    tiles: &[AssetTile],
    query: &str,
    category: Option<&str>,
) -> Vec<AssetTile> {
    let q = query.trim().to_ascii_lowercase();
    tiles
        .iter()
        .filter(|t| {
            let cat_ok = match category {
                Some(c) if !c.is_empty() && c != "all" => {
                    t.category.as_deref().is_some_and(|tc| tc.eq_ignore_ascii_case(c))
                }
                _ => true,
            };
            let q_ok = q.is_empty()
                || t.name.to_ascii_lowercase().contains(&q)
                || t.category
                    .as_deref()
                    .is_some_and(|tc| tc.to_ascii_lowercase().contains(&q));
            cat_ok && q_ok
        })
        .cloned()
        .collect()
}

#[component]
pub fn AssetTileGrid(
    tiles: Vec<AssetTile>,
    #[props(default)] selected_id: Option<String>,
    #[props(default = true)] show_search: bool,
    #[props(default = true)] checkerboard: bool,
    #[props(default)] action_label: Option<String>,
    #[props(default)] on_select: Option<EventHandler<String>>,
    #[props(default)] on_activate: Option<EventHandler<String>>,
) -> Element {
    let mut query = use_signal(String::new);
    let mut active_cat = use_signal(|| "all".to_string());
    let mut prev_sel = use_signal(|| selected_id.clone());
    let mut live_sel = use_signal(|| selected_id.clone());

    if *prev_sel.peek() != selected_id {
        prev_sel.set(selected_id.clone());
        live_sel.set(selected_id);
    }

    let mut categories: Vec<String> = Vec::new();
    for t in &tiles {
        if let Some(c) = &t.category {
            if !categories.iter().any(|existing| existing == c) {
                categories.push(c.clone());
            }
        }
    }

    let q_val = query();
    let cat_val = active_cat();
    let filtered = filter_asset_tiles(&tiles, &q_val, Some(&cat_val));
    let cur_sel = live_sel();

    rsx! {
        div {
            class: "cw-asset-panel",
            if show_search || !categories.is_empty() {
                div {
                    class: "cw-row-between",
                    style: "flex-wrap:wrap;gap:8px;",
                    if show_search {
                        div {
                            class: "cw-asset-search",
                            Icon { name: IconName::Search, size: 13, class: "cw-text-muted".to_string() }
                            input {
                                r#type: "text",
                                placeholder: "Filter assets...",
                                aria_label: "Filter assets",
                                value: "{q_val}",
                                oninput: move |evt| query.set(evt.value()),
                            }
                        }
                    }
                    if !categories.is_empty() {
                        div {
                            class: "cw-row-wrap",
                            style: "gap:5px;",
                            Button {
                                size: ControlSize::Sm,
                                variant: if cat_val == "all" { ButtonVariant::Accent } else { ButtonVariant::Standard },
                                onclick: move |_| active_cat.set("all".to_string()),
                                "All"
                            }
                            for c in categories {
                                {
                                    let c_click = c.clone();
                                    let is_on = cat_val == c;
                                    rsx! {
                                        Button {
                                            key: "{c}",
                                            size: ControlSize::Sm,
                                            variant: if is_on { ButtonVariant::Accent } else { ButtonVariant::Standard },
                                            onclick: move |_| active_cat.set(c_click.clone()),
                                            "{c}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            div {
                class: "cw-asset-grid",
                for tile in filtered {
                    {
                        let tid = tile.id.clone();
                        let tid_act = tile.id.clone();
                        let is_selected = cur_sel.as_deref() == Some(tile.id.as_str());
                        let rgb = track_color_rgb(&tile.accent_hex);
                        let initial = tile.name.chars().next().unwrap_or('A').to_string();
                        let act_lbl = action_label.clone();

                        rsx! {
                            div {
                                key: "{tile.id}",
                                "data-selected": "{is_selected}",
                                class: "cw-asset-card",
                                onclick: move |_| {
                                    live_sel.set(Some(tid.clone()));
                                    if let Some(cb) = &on_select {
                                        cb.call(tid.clone());
                                    }
                                },
                                div {
                                    "data-checker": "{checkerboard}",
                                    class: "cw-asset-thumb",
                                    if let Some(src) = &tile.image_src {
                                        img { src: "{src}", alt: "{tile.name}", class: "cw-canvas-item-img" }
                                    } else {
                                        span {
                                            style: "width:42px;height:42px;border-radius:12px;background:rgba({rgb},0.25);\
                                                    border:1.5px solid rgba({rgb},0.65);color:rgb({rgb});\
                                                    display:flex;align-items:center;justify-content:center;font-weight:800;",
                                            "{initial}"
                                        }
                                    }
                                    if let Some((dw, dh)) = tile.dimensions {
                                        span { class: "cw-asset-dim cw-mono", "{dw}×{dh}" }
                                    }
                                }
                                div {
                                    class: "cw-row-between",
                                    style: "gap:6px;",
                                    span {
                                        class: "cw-text-xs cw-text-fg cw-truncate",
                                        style: "font-weight:600;",
                                        "{tile.name}"
                                    }
                                    if let Some(lbl) = act_lbl {
                                        Button {
                                            size: ControlSize::Sm,
                                            variant: ButtonVariant::Subtle,
                                            onclick: move |evt: MouseEvent| {
                                                evt.stop_propagation();
                                                if let Some(cb) = &on_activate {
                                                    cb.call(tid_act.clone());
                                                }
                                            },
                                            "{lbl}"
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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SliceGridSpec {
    pub sheet_width: u32,
    pub sheet_height: u32,
    pub columns: u32,
    pub rows: u32,
    pub padding_px: u32,
    pub spacing_px: u32,
}

impl Default for SliceGridSpec {
    fn default() -> Self {
        Self {
            sheet_width: 384,
            sheet_height: 192,
            columns: 4,
            rows: 2,
            padding_px: 6,
            spacing_px: 6,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SliceRect {
    pub index: usize,
    pub row: u32,
    pub col: u32,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

pub fn compute_grid_slices(spec: SliceGridSpec) -> Vec<SliceRect> {
    let cols = spec.columns.clamp(1, 32);
    let rows = spec.rows.clamp(1, 32);
    let sw = (spec.sheet_width.max(32)) as f64;
    let sh = (spec.sheet_height.max(32)) as f64;
    let pad = (spec.padding_px as f64).min(sw * 0.25).min(sh * 0.25);
    let gap = (spec.spacing_px as f64).min(24.0);

    let avail_w = (sw - pad * 2.0 - gap * ((cols - 1) as f64)).max(cols as f64);
    let avail_h = (sh - pad * 2.0 - gap * ((rows - 1) as f64)).max(rows as f64);
    let cell_w = avail_w / (cols as f64);
    let cell_h = avail_h / (rows as f64);

    let mut slices = Vec::with_capacity((cols * rows) as usize);
    let mut index = 0;
    for r in 0..rows {
        for c in 0..cols {
            slices.push(SliceRect {
                index,
                row: r,
                col: c,
                x: pad + (c as f64) * (cell_w + gap),
                y: pad + (r as f64) * (cell_h + gap),
                width: cell_w,
                height: cell_h,
            });
            index += 1;
        }
    }
    slices
}

#[component]
pub fn GridSlicePreview(
    #[props(default)] spec: SliceGridSpec,
    #[props(default)] image_src: Option<String>,
    #[props(default)] selected_indices: Vec<usize>,
    #[props(default = true)] show_controls: bool,
    #[props(default)] on_change_spec: Option<EventHandler<SliceGridSpec>>,
    #[props(default)] on_select_slices: Option<EventHandler<Vec<usize>>>,
) -> Element {
    let mut prev_spec = use_signal(|| spec);
    let mut live_spec = use_signal(|| spec);
    let mut prev_sel = use_signal(|| selected_indices.clone());
    let mut live_sel = use_signal(|| selected_indices.clone());

    if *prev_spec.peek() != spec {
        prev_spec.set(spec);
        live_spec.set(spec);
    }
    if *prev_sel.peek() != selected_indices {
        prev_sel.set(selected_indices.clone());
        live_sel.set(selected_indices);
    }

    let s = live_spec();
    let sw = s.sheet_width.max(32) as f64;
    let sh = s.sheet_height.max(32) as f64;
    let slices = compute_grid_slices(s);
    let active_indices = live_sel.read().clone();

    let update_spec = move |mut ls: Signal<SliceGridSpec>, next: SliceGridSpec| {
        ls.set(next);
        if let Some(cb) = &on_change_spec {
            cb.call(next);
        }
    };

    rsx! {
        div {
            class: "cw-slicer-card",
            if show_controls {
                div {
                    class: "cw-inspector-grid",
                    ScrubNumberInput {
                        label: "Cols".to_string(),
                        value: s.columns as f64,
                        min: 1.0,
                        max: 16.0,
                        step: 1.0,
                        decimals: 0,
                        on_change: move |v: f64| {
                            let mut next = live_spec();
                            next.columns = v.round().clamp(1.0, 16.0) as u32;
                            update_spec(live_spec, next);
                        },
                    }
                    ScrubNumberInput {
                        label: "Rows".to_string(),
                        value: s.rows as f64,
                        min: 1.0,
                        max: 16.0,
                        step: 1.0,
                        decimals: 0,
                        on_change: move |v: f64| {
                            let mut next = live_spec();
                            next.rows = v.round().clamp(1.0, 16.0) as u32;
                            update_spec(live_spec, next);
                        },
                    }
                    ScrubNumberInput {
                        label: "Pad".to_string(),
                        value: s.padding_px as f64,
                        min: 0.0,
                        max: 32.0,
                        step: 1.0,
                        decimals: 0,
                        suffix: Some("px".into()),
                        on_change: move |v: f64| {
                            let mut next = live_spec();
                            next.padding_px = v.round().clamp(0.0, 32.0) as u32;
                            update_spec(live_spec, next);
                        },
                    }
                    ScrubNumberInput {
                        label: "Gap".to_string(),
                        value: s.spacing_px as f64,
                        min: 0.0,
                        max: 24.0,
                        step: 1.0,
                        decimals: 0,
                        suffix: Some("px".into()),
                        on_change: move |v: f64| {
                            let mut next = live_spec();
                            next.spacing_px = v.round().clamp(0.0, 24.0) as u32;
                            update_spec(live_spec, next);
                        },
                    }
                }
            }

            div {
                class: "cw-slicer-viewport",
                if let Some(src) = image_src {
                    img { src: "{src}", alt: "Sheet preview", class: "cw-slicer-img" }
                }
                for cell in slices {
                    {
                        let idx = cell.index;
                        let is_sel = active_indices.contains(&idx);
                        let l_pct = (cell.x / sw) * 100.0;
                        let t_pct = (cell.y / sh) * 100.0;
                        let w_pct = (cell.width / sw) * 100.0;
                        let h_pct = (cell.height / sh) * 100.0;
                        rsx! {
                            button {
                                key: "slice-{idx}",
                                r#type: "button",
                                aria_label: "Slice frame #{idx}",
                                "data-selected": "{is_sel}",
                                class: "cw-slicer-cell",
                                style: "left:{l_pct:.2}%;top:{t_pct:.2}%;width:{w_pct:.2}%;height:{h_pct:.2}%;",
                                onclick: move |_| {
                                    let mut next_sel = live_sel.read().clone();
                                    if let Some(pos) = next_sel.iter().position(|x| *x == idx) {
                                        next_sel.remove(pos);
                                    } else {
                                        next_sel.push(idx);
                                        next_sel.sort_unstable();
                                    }
                                    live_sel.set(next_sel.clone());
                                    if let Some(cb) = &on_select_slices {
                                        cb.call(next_sel);
                                    }
                                },
                                span { class: "cw-slicer-badge cw-mono", "#{idx}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
