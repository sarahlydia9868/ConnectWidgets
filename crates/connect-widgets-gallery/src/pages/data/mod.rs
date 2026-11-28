pub mod charts_and_kanban;
pub mod explorer_media;
pub mod file_importer;
pub mod filter_master;
pub mod json_transfer;
pub mod media_samples;
pub mod radar_metrics;
pub mod storage_propgrid;

use connect_widgets::{
    BadgeSeverity, ColumnAlign, DataTable, IconName, ListItem, ListView, PivotTabs, PresenceStatus,
    PropertyEntry, PropertyList, SectionHeader, TabOption, TableCell, TableColumn, TableRow,
    TagChip, ToggleSwitch, TreeNode, TreeView,
};
use dioxus::prelude::*;

use crate::sample_card::{ControlSampleCard, SampleGrid};

#[component]
pub fn DataPage() -> Element {
    let mut section = use_signal(|| "explorer".to_string());

    rsx! {
        div {
            class: "cw-stack-lg cw-w-full",
            div {
                class: "cw-row-between",
                SectionHeader { title: "Data & Charts".to_string() }
                PivotTabs {
                    tabs: vec![
                        TabOption::new("explorer", "Explorer & Media"),
                        TabOption::new("tables", "Tables & Trees"),
                        TabOption::new("inspectors", "Inspectors & Logs"),
                        TabOption::new("charts", "Charts & Metrics"),
                    ],
                    active_tab: section(),
                    on_change: move |t| section.set(t),
                }
            }

            match section().as_str() {
                "tables" => rsx! { TablesAndTreesSection {} },
                "inspectors" => rsx! {
                    SampleGrid {
                        storage_propgrid::StorageAndPropGridSection {}
                        json_transfer::JsonAndTransferSection {}
                        charts_and_kanban::KanbanAndVirtualLogSection {}
                    }
                },
                "charts" => rsx! {
                    SampleGrid {
                        charts_and_kanban::ChartsAndTelemetrySection {}
                        radar_metrics::RadarMetricsDemoSection {}
                    }
                },
                _ => rsx! { explorer_media::ExplorerAndMediaSection {} },
            }
        }
    }
}

#[component]
fn TablesAndTreesSection() -> Element {
    let mut selected_rows = use_signal(|| vec!["1".to_string()]);
    let mut virtual_mode = use_signal(|| false);
    let mut selected_node = use_signal(|| "win".to_string());
    let mut selected_member = use_signal(|| "m1".to_string());
    let mut tags = use_signal(|| {
        vec![
            "Desktop".to_string(),
            "WebAssembly".to_string(),
            "Mobile".to_string(),
            "Zero-Node CSS".to_string(),
        ]
    });

    let large_rows = use_hook(|| {
        (1..=1000)
            .map(|i| {
                let (mod_name, sev, st) = match i % 4 {
                    0 => ("studio", BadgeSeverity::Accent, "Active"),
                    1 => ("windows", BadgeSeverity::Success, "Stable"),
                    2 => ("data", BadgeSeverity::Success, "Stable"),
                    _ => ("overlays", BadgeSeverity::Caution, "Preview"),
                };
                TableRow {
                    id: i.to_string(),
                    cells: vec![
                        TableCell::plain(format!("Widget_{i:04}")).bold(),
                        TableCell::plain(mod_name),
                        TableCell::plain(format!("{:.1}", 1.8 + (i % 37) as f64 * 0.1)).mono(),
                        TableCell::badge(st, sev),
                    ],
                }
            })
            .collect::<Vec<_>>()
    });

    rsx! {
        SampleGrid {
            ControlSampleCard {
                full_span: true,
                title: "DataTable".to_string(),
                options_slot: Some(rsx! {
                    ToggleSwitch {
                        small: true,
                        checked: virtual_mode(),
                        on_toggle: move |v| virtual_mode.set(v),
                        on_label: Some("Virtual 1,000 rows".to_string()),
                        off_label: Some("Paginated (6 / page)".to_string()),
                    }
                }),
                code: "DataTable {\n    selectable: true,\n    resizable_columns: true,\n    page_size: Some(6),\n    columns: vec![TableColumn::new(\"name\", \"Component\", true).pinned_left()],\n    rows,\n}".to_string(),
                DataTable {
                    selectable: true,
                    resizable_columns: true,
                    page_size: if virtual_mode() { None } else { Some(6) },
                    virtual_row_height: if virtual_mode() { Some(42.0) } else { None },
                    viewport_height_px: if virtual_mode() { Some(280.0) } else { None },
                    selected_row_ids: selected_rows(),
                    on_selection_change: Some(EventHandler::new(move |ids| selected_rows.set(ids))),
                    columns: vec![
                        TableColumn::new("name", "Component", true).with_width(190.0).pinned_left(),
                        TableColumn::new("cat", "Module", true).with_width(140.0),
                        TableColumn::new("size", "Footprint", true).with_width(120.0).with_align(ColumnAlign::Right),
                        TableColumn::new("status", "Status", false).with_width(120.0).with_align(ColumnAlign::Center),
                    ],
                    rows: if virtual_mode() {
                        large_rows.clone()
                    } else {
                        large_rows[..18].to_vec()
                    },
                }
            }

            ControlSampleCard {
                full_span: true,
                title: "TreeView, ListView & TagChip".to_string(),
                code: "TreeView { nodes: tree, selected_id: Some(selected_node()), on_select_node: move |id| selected_node.set(id) }\nListView { items: members, selected_id: Some(selected_member()), on_select: move |id| selected_member.set(id) }".to_string(),
                div {
                    class: "cw-grid-2",
                    TreeView {
                        default_expanded_ids: vec!["crates".into(), "windows".into()],
                        selected_id: Some(selected_node()),
                        on_select_node: move |id| selected_node.set(id),
                        nodes: vec![TreeNode::new("crates", "crates/connect-widgets")
                            .with_icon(IconName::Folder)
                            .with_children(vec![
                                TreeNode::new("windows", "src/windows")
                                    .with_icon(IconName::Folder)
                                    .with_children(vec![
                                        TreeNode::new("win", "resizable_window.rs").with_icon(IconName::FileCode),
                                        TreeNode::new("flt", "floating_window.rs").with_icon(IconName::FileCode),
                                    ]),
                                TreeNode::new("lib", "src/lib.rs").with_icon(IconName::FileCode),
                            ])],
                    }

                    div {
                        class: "cw-stack-md",
                        ListView {
                            selected_id: Some(selected_member()),
                            on_select: move |id| selected_member.set(id),
                            items: vec![
                                ListItem::new("m1", "Sarah Lydia")
                                    .with_subtitle("Design Systems Lead")
                                    .with_avatar("Sarah Lydia", PresenceStatus::Online),
                                ListItem::new("m2", "Alex Morgan")
                                    .with_subtitle("Rust Systems Engineer")
                                    .with_avatar("Alex Morgan", PresenceStatus::Busy),
                            ],
                        }

                        div {
                            class: "cw-row-wrap",
                            for tag in tags.read().clone() {
                                {
                                    let t_lbl = tag.clone();
                                    let t_rm = tag.clone();
                                    rsx! {
                                        TagChip {
                                            key: "{t_lbl}",
                                            label: t_lbl,
                                            on_remove: Some(EventHandler::new(move |_| {
                                                tags.write().retain(|x| x != &t_rm);
                                            })),
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            ControlSampleCard {
                full_span: true,
                title: "PropertyList".to_string(),
                code: "PropertyList {\n    title: Some(\"Crate Metadata\".into()),\n    entries: vec![PropertyEntry::new(\"id\", \"Package\", \"connect-widgets\").mono().copyable()],\n}".to_string(),
                PropertyList {
                    title: Some("Workspace Crate Metadata".to_string()),
                    entries: vec![
                        PropertyEntry::new("pkg", "Crate Name", "connect-widgets").mono().copyable(),
                        PropertyEntry::new("framework", "Runtime", "Dioxus 0.6 VirtualDom"),
                        PropertyEntry::new("targets", "Targets", "Desktop · Web · Android · iOS"),
                        PropertyEntry::new("safety", "Unsafe Code", "Forbid")
                            .with_badge(BadgeSeverity::Success),
                    ],
                }
            }

            filter_master::FilterMasterSection {}
        }
    }
}
