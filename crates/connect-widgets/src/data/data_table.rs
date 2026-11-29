use std::rc::Rc;

use dioxus::prelude::*;

pub use super::data_table_model::{
    clamp_column_width, paginate_slice_bounds, ColumnAlign, ColumnPin, TableCell, TableColumn,
    TableRow,
};
use super::virtual_log::compute_virtual_window;
use crate::feedback::InfoBadge;
use crate::icons::{Icon, IconName};
use crate::inputs::{Button, ButtonVariant, Checkbox, ControlSize};

#[derive(Clone, Copy)]
struct ColResizeDrag {
    col_idx: usize,
    start_x: f64,
    orig_w: f64,
    min_w: f64,
}

#[component]
pub fn DataTable(
    columns: Vec<TableColumn>,
    rows: Vec<TableRow>,
    #[props(default = false)] selectable: bool,
    #[props(default)] selected_row_ids: Vec<String>,
    #[props(default)] on_selection_change: Option<EventHandler<Vec<String>>>,
    #[props(default = false)] resizable_columns: bool,
    #[props(default)] page_size: Option<usize>,
    #[props(default)] virtual_row_height: Option<f64>,
    #[props(default)] viewport_height_px: Option<f64>,
    #[props(default = "No records available".to_string())] empty_label: String,
) -> Element {
    let mut sort_col: Signal<Option<usize>> = use_signal(|| None);
    let mut sort_asc = use_signal(|| true);
    let mut cur_page = use_signal(|| 1_usize);
    let mut scroll_top = use_signal(|| 0.0_f64);
    let mut wrap_el: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let mut col_widths = use_signal(|| {
        columns
            .iter()
            .map(|c| c.width_px.unwrap_or(160.0))
            .collect::<Vec<f64>>()
    });
    let mut resize_drag: Signal<Option<ColResizeDrag>> = use_signal(|| None);

    if col_widths.peek().len() != columns.len() {
        col_widths.set(columns.iter().map(|c| c.width_px.unwrap_or(160.0)).collect());
    }

    let mut sorted_rows = rows.clone();
    if let Some(col_idx) = sort_col() {
        let asc = sort_asc();
        sorted_rows.sort_by(|a, b| {
            let ka = a.cells.get(col_idx).map(|c| c.sort_key.as_str()).unwrap_or("");
            let kb = b.cells.get(col_idx).map(|c| c.sort_key.as_str()).unwrap_or("");
            let ord = match (ka.parse::<f64>(), kb.parse::<f64>()) {
                (Ok(na), Ok(nb)) => na.partial_cmp(&nb).unwrap_or(std::cmp::Ordering::Equal),
                _ => ka.cmp(kb),
            };
            if asc { ord } else { ord.reverse() }
        });
    }

    let total_sorted = sorted_rows.len();
    let (paged_rows, page_meta) = if let Some(ps) = page_size {
        let (st, en, tp) = paginate_slice_bounds(total_sorted, cur_page(), ps);
        let clamped_p = cur_page().clamp(1, tp);
        (sorted_rows[st..en].to_vec(), Some((st, en, clamped_p, tp)))
    } else {
        (sorted_rows, None)
    };

    let vp_h = viewport_height_px;
    let (visible_rows, top_pad, bot_pad) = match (virtual_row_height, vp_h) {
        (Some(rh), Some(vh)) if !paged_rows.is_empty() => {
            let (st, en, tp, bp) =
                compute_virtual_window(scroll_top(), vh.max(120.0), rh.max(28.0), paged_rows.len(), 5);
            (paged_rows[st..en].to_vec(), tp, bp)
        }
        _ => (paged_rows.clone(), 0.0, 0.0),
    };

    let all_selected = !rows.is_empty() && rows.iter().all(|r| selected_row_ids.contains(&r.id));
    let some_selected = !all_selected && rows.iter().any(|r| selected_row_ids.contains(&r.id));
    let all_ids: Vec<String> = rows.iter().map(|r| r.id.clone()).collect();
    let widths = col_widths.read().clone();
    let sticky_head = vp_h.is_some();
    let total_colspan = columns.len() + usize::from(selectable);
    let wrap_style = match vp_h {
        Some(h) => format!("max-height:{h:.0}px;overflow:auto;"),
        None => String::new(),
    };
    let table_layout = if resizable_columns { "table-layout:fixed;" } else { "" };

    let mut left_offsets = vec![0.0_f64; columns.len()];
    let mut running_left = 0.0_f64;
    for (i, col) in columns.iter().enumerate() {
        if col.pin == ColumnPin::Left {
            left_offsets[i] = running_left;
            running_left += widths.get(i).copied().unwrap_or(160.0);
        }
    }

    rsx! {
        if let Some(active_drag) = resize_drag() {
            div {
                style: "position:fixed;inset:0;z-index:9999;cursor:col-resize;user-select:none;",
                onmousemove: move |evt| {
                    if evt.data().held_buttons().is_empty() {
                        resize_drag.set(None);
                        return;
                    }
                    let dx = evt.data().client_coordinates().x - active_drag.start_x;
                    let next_w = clamp_column_width(active_drag.orig_w, dx, active_drag.min_w);
                    if let Some(slot) = col_widths.write().get_mut(active_drag.col_idx) {
                        *slot = next_w;
                    }
                },
                onmouseup: move |_| resize_drag.set(None),
            }
        }

        div {
            class: "cw-card cw-stack-xs",
            style: "border-radius:18px;overflow:hidden;",
            div {
                class: "cw-table-wrap",
                style: "border-radius:0;{wrap_style}",
                onmounted: move |evt| wrap_el.set(Some(evt.data())),
                onscroll: move |_| {
                    if virtual_row_height.is_some() {
                        spawn(async move {
                            if let Some(el) = wrap_el() {
                                if let Ok(off) = el.get_scroll_offset().await {
                                    scroll_top.set(off.y);
                                }
                            }
                        });
                    }
                },
                table {
                    class: "cw-table",
                    style: "{table_layout}",
                    thead {
                        ontouchmove: move |evt| {
                            if let (Some(active_drag), Some(t)) = (resize_drag(), evt.data().touches().first()) {
                                evt.prevent_default();
                                let dx = t.client_coordinates().x - active_drag.start_x;
                                let next_w = clamp_column_width(active_drag.orig_w, dx, active_drag.min_w);
                                if let Some(slot) = col_widths.write().get_mut(active_drag.col_idx) {
                                    *slot = next_w;
                                }
                            }
                        },
                        ontouchend: move |_| {
                            if resize_drag().is_some() {
                                resize_drag.set(None);
                            }
                        },
                        ontouchcancel: move |_| {
                            if resize_drag().is_some() {
                                resize_drag.set(None);
                            }
                        },
                        tr {
                            if selectable {
                                th {
                                    class: if sticky_head { "cw-th-sticky" } else { "" },
                                    style: "width:44px;",
                                    Checkbox {
                                        checked: all_selected,
                                        indeterminate: some_selected,
                                        on_change: move |next| {
                                            if let Some(cb) = &on_selection_change {
                                                cb.call(if next { all_ids.clone() } else { Vec::new() });
                                            }
                                        },
                                    }
                                }
                            }
                            for (idx, col) in columns.iter().enumerate() {
                                {
                                    let align_style = match col.align {
                                        ColumnAlign::Left => "text-align:left;",
                                        ColumnAlign::Center => "text-align:center;",
                                        ColumnAlign::Right => "text-align:right;",
                                    };
                                    let w_px = widths.get(idx).copied().unwrap_or(160.0);
                                    let w_style = if resizable_columns || col.width_px.is_some() || col.pin != ColumnPin::None {
                                        format!("width:{w_px:.0}px;min-width:{:.0}px;", col.min_width_px)
                                    } else {
                                        String::new()
                                    };
                                    let (pin_cls, pin_style) = match col.pin {
                                        ColumnPin::Left => (
                                            "cw-col-pin-left",
                                            format!("left:{:.0}px;", left_offsets[idx]),
                                        ),
                                        ColumnPin::Right => ("cw-col-pin-right", "right:0px;".to_string()),
                                        ColumnPin::None => ("", String::new()),
                                    };
                                    let th_cls = if sticky_head {
                                        format!("cw-th-sticky {pin_cls}")
                                    } else {
                                        pin_cls.to_string()
                                    };
                                    let sortable = col.sortable;
                                    let header = col.header.clone();
                                    let is_sorted = sort_col() == Some(idx);
                                    let min_w = col.min_width_px;
                                    rsx! {
                                        th {
                                            key: "{col.key}",
                                            class: "{th_cls}",
                                            style: "position:relative;{align_style}{w_style}{pin_style}",
                                            if sortable {
                                                button {
                                                    r#type: "button",
                                                    class: "cw-row",
                                                    style: "display:inline-flex;gap:4px;cursor:pointer;font-weight:700;color:inherit;text-transform:inherit;font-size:inherit;",
                                                    onclick: move |_| {
                                                        if sort_col() == Some(idx) {
                                                            sort_asc.set(!sort_asc());
                                                        } else {
                                                            sort_col.set(Some(idx));
                                                            sort_asc.set(true);
                                                        }
                                                    },
                                                    span { class: "cw-truncate", "{header}" }
                                                    if is_sorted {
                                                        Icon {
                                                            name: if sort_asc() { IconName::ChevronUp } else { IconName::ChevronDown },
                                                            size: 13,
                                                            class: "cw-text-accent".to_string(),
                                                        }
                                                    }
                                                }
                                            } else {
                                                span { class: "cw-truncate", "{header}" }
                                            }
                                            if resizable_columns {
                                                span {
                                                    role: "separator",
                                                    aria_label: "Resize {header} column",
                                                    class: "cw-col-resizer",
                                                    style: "touch-action:none;",
                                                    onmousedown: move |evt| {
                                                        evt.prevent_default();
                                                        evt.stop_propagation();
                                                        let start_x = evt.data().client_coordinates().x;
                                                        let orig_w = col_widths.read().get(idx).copied().unwrap_or(w_px);
                                                        resize_drag.set(Some(ColResizeDrag {
                                                            col_idx: idx,
                                                            start_x,
                                                            orig_w,
                                                            min_w,
                                                        }));
                                                    },
                                                    ontouchstart: move |evt| {
                                                        if let Some(t) = evt.data().touches().first() {
                                                            evt.prevent_default();
                                                            evt.stop_propagation();
                                                            let start_x = t.client_coordinates().x;
                                                            let orig_w = col_widths.read().get(idx).copied().unwrap_or(w_px);
                                                            resize_drag.set(Some(ColResizeDrag {
                                                                col_idx: idx,
                                                                start_x,
                                                                orig_w,
                                                                min_w,
                                                            }));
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
                    tbody {
                        if visible_rows.is_empty() {
                            tr {
                                td {
                                    colspan: "{total_colspan}",
                                    class: "cw-text-xs cw-text-subtle",
                                    style: "text-align:center;padding:24px;",
                                    "{empty_label}"
                                }
                            }
                        } else {
                            if top_pad > 0.5 {
                                tr {
                                    aria_hidden: "true",
                                    td {
                                        colspan: "{total_colspan}",
                                        style: "height:{top_pad:.1}px;padding:0;border:0;",
                                    }
                                }
                            }
                            for row in visible_rows.iter() {
                                {
                                    let (row_id, key_id) = (row.id.clone(), row.id.clone());
                                    let selected = selected_row_ids.contains(&row_id);
                                    let current_sel = selected_row_ids.clone();
                                    let row_h_style = virtual_row_height
                                        .map(|rh| format!("height:{rh:.0}px;"))
                                        .unwrap_or_default();
                                    rsx! {
                                        tr {
                                            key: "{key_id}",
                                            "data-selected": "{selected}",
                                            style: "{row_h_style}",
                                            if selectable {
                                                td {
                                                    style: "width:44px;",
                                                    Checkbox {
                                                        checked: selected,
                                                        on_change: move |next| {
                                                            if let Some(cb) = &on_selection_change {
                                                                let mut updated = current_sel.clone();
                                                                if next {
                                                                    if !updated.contains(&row_id) {
                                                                        updated.push(row_id.clone());
                                                                    }
                                                                } else {
                                                                    updated.retain(|x| x != &row_id);
                                                                }
                                                                cb.call(updated);
                                                            }
                                                        },
                                                    }
                                                }
                                            }
                                            for (c_idx, cell) in row.cells.iter().enumerate() {
                                                {
                                                    let col_meta = columns.get(c_idx);
                                                    let align = col_meta.map(|c| c.align).unwrap_or_default();
                                                    let pin = col_meta.map(|c| c.pin).unwrap_or_default();
                                                    let td_style = match align {
                                                        ColumnAlign::Left => "text-align:left;",
                                                        ColumnAlign::Center => "text-align:center;",
                                                        ColumnAlign::Right => "text-align:right;",
                                                    };
                                                    let (pin_cls, pin_pos) = match pin {
                                                        ColumnPin::Left => (
                                                            "cw-col-pin-left",
                                                            format!("left:{:.0}px;", left_offsets.get(c_idx).copied().unwrap_or(0.0)),
                                                        ),
                                                        ColumnPin::Right => ("cw-col-pin-right", "right:0px;".to_string()),
                                                        ColumnPin::None => ("", String::new()),
                                                    };
                                                    let cell_cls = if cell.mono {
                                                        format!("cw-mono cw-truncate {pin_cls}")
                                                    } else {
                                                        format!("cw-truncate {pin_cls}")
                                                    };
                                                    let weight = if cell.bold { "font-weight:600;" } else { "" };
                                                    rsx! {
                                                        td {
                                                            key: "{c_idx}",
                                                            class: "{cell_cls}",
                                                            style: "{td_style}{weight}{pin_pos}",
                                                            if let Some(sev) = cell.badge {
                                                                InfoBadge { value: cell.text.clone(), severity: sev }
                                                            } else {
                                                                "{cell.text}"
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            if bot_pad > 0.5 {
                                tr {
                                    aria_hidden: "true",
                                    td {
                                        colspan: "{total_colspan}",
                                        style: "height:{bot_pad:.1}px;padding:0;border:0;",
                                    }
                                }
                            }
                        }
                    }
                }
            }

            if let Some((st, en, cp, tp)) = page_meta {
                div {
                    class: "cw-row-between",
                    style: "padding:8px 14px;border-top:1px solid var(--cw-border);background:var(--cw-bg-subtle);",
                    span {
                        class: "cw-mono cw-text-xs cw-text-muted",
                        if total_sorted == 0 {
                            "0 rows"
                        } else {
                            "{st + 1}–{en} of {total_sorted}"
                        }
                    }
                    div {
                        class: "cw-row",
                        style: "gap:6px;",
                        Button {
                            size: ControlSize::Sm,
                            variant: ButtonVariant::Standard,
                            disabled: cp <= 1,
                            onclick: move |_| cur_page.set(cp.saturating_sub(1).max(1)),
                            "Prev"
                        }
                        span {
                            class: "cw-mono cw-text-xs cw-text-fg",
                            style: "padding:0 6px;font-weight:600;",
                            "{cp} / {tp}"
                        }
                        Button {
                            size: ControlSize::Sm,
                            variant: ButtonVariant::Standard,
                            disabled: cp >= tp,
                            onclick: move |_| cur_page.set((cp + 1).min(tp)),
                            "Next"
                        }
                    }
                }
            }
        }
    }
}
