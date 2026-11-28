use dioxus::prelude::*;

use crate::feedback::{BadgeSeverity, InfoBadge};
use crate::icons::{Icon, IconName};
use crate::inputs::Checkbox;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ColumnAlign {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TableColumn {
    pub key: String,
    pub header: String,
    pub sortable: bool,
    pub align: ColumnAlign,
}

impl TableColumn {
    pub fn new(key: impl Into<String>, header: impl Into<String>, sortable: bool) -> Self {
        Self {
            key: key.into(),
            header: header.into(),
            sortable,
            align: ColumnAlign::Left,
        }
    }

    pub fn with_align(mut self, align: ColumnAlign) -> Self {
        self.align = align;
        self
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TableCell {
    pub text: String,
    pub sort_key: String,
    pub mono: bool,
    pub bold: bool,
    pub badge: Option<BadgeSeverity>,
}

impl TableCell {
    pub fn plain(text: impl Into<String>) -> Self {
        let t = text.into();
        Self {
            sort_key: t.clone(),
            text: t,
            mono: false,
            bold: false,
            badge: None,
        }
    }

    pub fn bold(mut self) -> Self {
        self.bold = true;
        self
    }

    pub fn mono(mut self) -> Self {
        self.mono = true;
        self
    }

    pub fn badge(text: impl Into<String>, severity: BadgeSeverity) -> Self {
        let t = text.into();
        Self {
            sort_key: t.clone(),
            text: t,
            mono: false,
            bold: false,
            badge: Some(severity),
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TableRow {
    pub id: String,
    pub cells: Vec<TableCell>,
}

#[component]
pub fn DataTable(
    columns: Vec<TableColumn>,
    rows: Vec<TableRow>,
    #[props(default = false)] selectable: bool,
    #[props(default)] selected_row_ids: Vec<String>,
    #[props(default)] on_selection_change: Option<EventHandler<Vec<String>>>,
    #[props(default = "No records available".to_string())] empty_label: String,
) -> Element {
    let mut sort_col: Signal<Option<usize>> = use_signal(|| None);
    let mut sort_asc = use_signal(|| true);

    let mut display_rows = rows.clone();
    if let Some(col_idx) = sort_col() {
        let asc = sort_asc();
        display_rows.sort_by(|a, b| {
            let ka = a.cells.get(col_idx).map(|c| c.sort_key.as_str()).unwrap_or("");
            let kb = b.cells.get(col_idx).map(|c| c.sort_key.as_str()).unwrap_or("");
            let ord = match (ka.parse::<f64>(), kb.parse::<f64>()) {
                (Ok(na), Ok(nb)) => na.partial_cmp(&nb).unwrap_or(std::cmp::Ordering::Equal),
                _ => ka.cmp(kb),
            };
            if asc { ord } else { ord.reverse() }
        });
    }

    let all_selected = !rows.is_empty() && rows.iter().all(|r| selected_row_ids.contains(&r.id));
    let some_selected = !all_selected && rows.iter().any(|r| selected_row_ids.contains(&r.id));
    let all_ids: Vec<String> = rows.iter().map(|r| r.id.clone()).collect();

    rsx! {
        div {
            class: "cw-card cw-table-wrap",
            table {
                class: "cw-table",
                thead {
                    tr {
                        if selectable {
                            th {
                                style: "width:42px;",
                                Checkbox {
                                    checked: all_selected,
                                    indeterminate: some_selected,
                                    on_change: move |next| {
                                        if let Some(cb) = &on_selection_change {
                                            if next {
                                                cb.call(all_ids.clone());
                                            } else {
                                                cb.call(Vec::new());
                                            }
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
                                let sortable = col.sortable;
                                let header = col.header.clone();
                                let is_sorted = sort_col() == Some(idx);
                                rsx! {
                                    th {
                                        key: "{col.key}",
                                        style: "{align_style}",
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
                                                span { "{header}" }
                                                if is_sorted {
                                                    Icon {
                                                        name: if sort_asc() { IconName::ChevronUp } else { IconName::ChevronDown },
                                                        size: 13,
                                                        class: "cw-text-accent".to_string(),
                                                    }
                                                }
                                            }
                                        } else {
                                            span { "{header}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                tbody {
                    if display_rows.is_empty() {
                        tr {
                            td {
                                colspan: "{columns.len() + usize::from(selectable)}",
                                class: "cw-text-xs cw-text-subtle",
                                style: "text-align:center;padding:24px;",
                                "{empty_label}"
                            }
                        }
                    } else {
                        for row in display_rows.iter() {
                            {
                                let row_id = row.id.clone();
                                let selected = selected_row_ids.contains(&row_id);
                                let current_sel = selected_row_ids.clone();
                                rsx! {
                                    tr {
                                        key: "{row_id}",
                                        "data-selected": "{selected}",
                                        if selectable {
                                            td {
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
                                                let align = columns.get(c_idx).map(|c| c.align).unwrap_or_default();
                                                let td_style = match align {
                                                    ColumnAlign::Left => "text-align:left;",
                                                    ColumnAlign::Center => "text-align:center;",
                                                    ColumnAlign::Right => "text-align:right;",
                                                };
                                                let cell_cls = if cell.mono { "cw-mono" } else { "" };
                                                let weight = if cell.bold { "font-weight:600;" } else { "" };
                                                rsx! {
                                                    td {
                                                        key: "{c_idx}",
                                                        class: "{cell_cls}",
                                                        style: "{td_style}{weight}",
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
                    }
                }
            }
        }
    }
}
