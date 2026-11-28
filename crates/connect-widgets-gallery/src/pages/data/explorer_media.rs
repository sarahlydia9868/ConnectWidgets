use std::sync::Arc;

use connect_widgets::{
    use_toast, BadgeSeverity, FileDropzone, FlyoutMenuItem, IconName, ListItem, ListView,
    ListViewLayout, MediaKind, MediaPreviewer, ModalDialog, PropertyEntry, PropertyList,
    ResizableSplitPane, StatusSeverity, TreeNode, TreeView,
};
use dioxus::html::FileEngine;
use dioxus::prelude::*;

use super::file_importer::import_files_from_engine;
use super::media_samples::{discover_explorer_entries, use_sample_media_server, ExplorerEntry};
use crate::sample_card::{ControlSampleCard, SampleGrid};

pub(super) fn severity_for_kind(kind: &MediaKind) -> BadgeSeverity {
    match kind {
        MediaKind::Image => BadgeSeverity::Accent,
        MediaKind::Video => BadgeSeverity::Success,
        MediaKind::Audio => BadgeSeverity::Caution,
        MediaKind::Text { .. } => BadgeSeverity::Neutral,
        MediaKind::Binary => BadgeSeverity::Neutral,
    }
}

pub(super) fn build_folder_tree(entries: &[ExplorerEntry]) -> Vec<TreeNode> {
    let groups = [
        ("imported", "Imported Files", IconName::Upload),
        ("images", "Images", IconName::Palette),
        ("videos", "Videos", IconName::Film),
        ("audio", "Audio", IconName::Volume),
        ("docs", "Data & Docs", IconName::FileCode),
    ];

    let mut folder_nodes = Vec::new();
    for (fid, label, icon) in groups {
        let children: Vec<TreeNode> = entries
            .iter()
            .filter(|e| e.folder_id == fid)
            .map(|e| {
                let mut n = TreeNode::new(&e.source.id, &e.source.name)
                    .with_icon(e.source.kind.icon());
                if let Some(m) = &e.source.meta {
                    let size_only = m.split(" · ").next().unwrap_or(m);
                    n = n.with_meta(size_only);
                }
                n
            })
            .collect();
        if !children.is_empty() {
            let count = children.len().to_string();
            folder_nodes.push(
                TreeNode::new(format!("folder:{fid}"), label)
                    .with_icon(icon)
                    .with_badge(count)
                    .with_children(children),
            );
        }
    }

    vec![TreeNode::new("folder:all", "Workspace Media")
        .with_icon(IconName::FolderTree)
        .with_badge(entries.len().to_string())
        .with_children(folder_nodes)]
}

#[component]
pub fn ExplorerAndMediaSection() -> Element {
    let mut toast = use_toast();
    let mut entries = use_signal(discover_explorer_entries);
    use_sample_media_server(entries);

    let default_file_id = entries
        .read()
        .first()
        .map(|e| e.source.id.clone())
        .unwrap_or_default();

    let mut active_folder = use_signal(|| "all".to_string());
    let mut selected_file_id = use_signal(|| default_file_id.clone());
    let mut multi_ids = use_signal(|| vec![default_file_id]);
    let mut props_target_id: Signal<Option<String>> = use_signal(|| None);

    let snapshot = entries.read().clone();
    let tree_nodes = build_folder_tree(&snapshot);
    let cur_folder = active_folder();
    let cur_file = selected_file_id();

    let folder_items: Vec<ListItem> = snapshot
        .iter()
        .filter(|e| cur_folder == "all" || e.folder_id == cur_folder)
        .map(|e| {
            let size_only = e
                .source
                .meta
                .as_deref()
                .and_then(|m| m.split(" · ").next())
                .unwrap_or("")
                .to_string();
            let mut item = ListItem::new(&e.source.id, &e.source.name)
                .with_icon(e.source.kind.icon())
                .with_badge(
                    e.source.kind.badge_label(),
                    severity_for_kind(&e.source.kind),
                );
            if let Some(sub) = &e.source.subtitle {
                item = item.with_subtitle(sub);
            }
            if !size_only.is_empty() {
                item = item.with_meta(size_only);
            }
            item
        })
        .collect();

    let folder_ids: Vec<String> = folder_items.iter().map(|i| i.id.clone()).collect();
    let cur_pos_idx = folder_ids.iter().position(|id| id == &cur_file);
    let pos_label = cur_pos_idx.map(|i| format!("{} / {}", i + 1, folder_ids.len()));
    let prev_id = cur_pos_idx
        .filter(|&i| i > 0)
        .and_then(|i| folder_ids.get(i - 1).cloned());
    let next_id = cur_pos_idx.and_then(|i| folder_ids.get(i + 1).cloned());
    let has_prev = prev_id.is_some();
    let has_next = next_id.is_some();

    let active_source = snapshot
        .iter()
        .find(|e| e.source.id == cur_file)
        .map(|e| e.source.clone());

    let cur_props_target = props_target_id();
    let props_rows: Option<(String, Vec<PropertyEntry>)> = cur_props_target.and_then(|pid| {
        if let Some(fid) = pid.strip_prefix("folder:") {
            let count = snapshot
                .iter()
                .filter(|e| fid == "all" || e.folder_id == fid)
                .count();
            return Some((
                "Folder Properties".to_string(),
                vec![
                    PropertyEntry::new("id", "Folder ID", fid).mono().copyable(),
                    PropertyEntry::new("items", "Items Count", format!("{count} items")),
                    PropertyEntry::new("mode", "Access", "Direct Path / Zero-Copy"),
                ],
            ));
        }
        let ent = snapshot.iter().find(|e| e.source.id == pid)?;
        let exact_bytes = ent
            .disk_path
            .as_ref()
            .and_then(|p| std::fs::metadata(p).ok().map(|m| (m.len(), m.permissions().readonly())));
        let mut list = vec![
            PropertyEntry::new("name", "Name", &ent.source.name).mono().copyable(),
            PropertyEntry::new("folder", "Category", ent.folder_id),
            PropertyEntry::new("type", "Format", ent.source.kind.badge_label())
                .with_badge(severity_for_kind(&ent.source.kind)),
            PropertyEntry::new(
                "meta",
                "Summary",
                ent.source.meta.clone().unwrap_or_else(|| "—".to_string()),
            ),
        ];
        if let Some((bytes, ro)) = exact_bytes {
            list.push(PropertyEntry::new("bytes", "Exact Size", format!("{bytes} bytes")).mono());
            list.push(PropertyEntry::new(
                "perm",
                "Permissions",
                if ro { "Read-only" } else { "Read / Write" },
            ));
        }
        list.push(
            PropertyEntry::new(
                "path",
                "Path",
                ent.disk_path
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| {
                        if ent.source.name == "Cargo.toml" || ent.source.name == "README.md" {
                            std::env::current_dir()
                                .map(|d| d.join(&ent.source.name).display().to_string())
                                .unwrap_or_else(|_| ent.source.name.clone())
                        } else {
                            "In-memory Sample".to_string()
                        }
                    }),
            )
            .mono()
            .copyable(),
        );
        Some(("File Properties".to_string(), list))
    });

    let tree_selected = if snapshot.iter().any(|e| e.source.id == cur_file) {
        Some(cur_file.clone())
    } else {
        Some(format!("folder:{cur_folder}"))
    };

    let ctx_menu = vec![
        FlyoutMenuItem::new("preview", "Preview").with_icon(IconName::Eye),
        FlyoutMenuItem::new("copy_path", "Copy Path")
            .with_icon(IconName::Copy)
            .with_shortcut("Ctrl+C"),
        FlyoutMenuItem::new("properties", "Properties")
            .with_icon(IconName::Info)
            .with_shortcut("Alt+Enter"),
    ];

    let handle_ctx = move |(target_id, action): (String, String)| {
        if let Some(fid) = target_id.strip_prefix("folder:") {
            active_folder.set(fid.to_string());
            if action == "copy_path" {
                let _ = document::eval(&format!(
                    "if (navigator.clipboard) {{ navigator.clipboard.writeText({fid:?}).catch(() => {{}}); }}"
                ));
                toast.push("Copied folder ID", Some(fid.to_string()), StatusSeverity::Success);
            } else if action == "properties" {
                props_target_id.set(Some(target_id));
            }
            return;
        }
        selected_file_id.set(target_id.clone());
        if action == "copy_path" {
            let path_str = entries
                .read()
                .iter()
                .find(|e| e.source.id == target_id)
                .map(|e| {
                    e.disk_path
                        .as_ref()
                        .map(|p| p.display().to_string())
                        .unwrap_or_else(|| e.source.name.clone())
                })
                .unwrap_or(target_id);
            let _ = document::eval(&format!(
                "if (navigator.clipboard) {{ navigator.clipboard.writeText({path_str:?}).catch(() => {{}}); }}"
            ));
            toast.push("Copied path", Some(path_str), StatusSeverity::Success);
        } else if action == "properties" {
            props_target_id.set(Some(target_id));
        }
    };

    let ctx_tree = ctx_menu.clone();
    let handle_ctx_tree = handle_ctx;
    let handle_ctx_list = handle_ctx;

    let handle_import = move |engine: Arc<dyn FileEngine>| {
        spawn(async move {
            let added = import_files_from_engine(engine).await;
            if let Some(first) = added.first() {
                let first_id = first.source.id.clone();
                let first_name = first.source.name.clone();
                let count = added.len();
                let mut list = entries.write();
                for item in added.into_iter().rev() {
                    list.insert(0, item);
                }
                drop(list);
                selected_file_id.set(first_id);
                let msg = if count == 1 {
                    first_name
                } else {
                    format!("{count} files imported")
                };
                toast.push("Opened media", Some(msg), StatusSeverity::Success);
            }
        });
    };
    let handle_drop_preview = handle_import;

    rsx! {
        SampleGrid {
            ControlSampleCard {
                full_span: true,
                title: "TreeView, ListView & MediaPreviewer".to_string(),
                code: "FileDropzone { compact: true, multiple: true, on_files_engine: Some(EventHandler::new(handle_import)) }\nResizableSplitPane {\n    first: rsx! { TreeView { searchable: true, context_items, on_context_action, nodes, on_select_node } },\n    second: rsx! { ListView { searchable: true, show_layout_switcher: true, context_items, items, on_select } },\n}\nMediaPreviewer { source: active_source, on_drop_files: Some(EventHandler::new(handle_import)) }".to_string(),
                div {
                    class: "cw-stack-md cw-w-full",
                    FileDropzone {
                        compact: true,
                        multiple: true,
                        accept: ".png,.jpg,.jpeg,.webp,.gif,.svg,.mp4,.webm,.wav,.mp3,.ogg,.txt,.csv,.tsv,.json,.md,.toml,.rs,.log".to_string(),
                        prompt_prefix: "Drop local files or".to_string(),
                        browse_label: "open from computer".to_string(),
                        hint: "Images · Video · Audio · TXT / CSV / JSON / MD".to_string(),
                        on_files_engine: Some(EventHandler::new(handle_import)),
                    }
                    ResizableSplitPane {
                        default_ratio: 0.38,
                        min_ratio: 0.24,
                        max_ratio: 0.65,
                        min_height_px: 320,
                        first: rsx! {
                            TreeView {
                                searchable: true,
                                show_toolbar: true,
                                context_items: ctx_tree,
                                on_context_action: Some(EventHandler::new(handle_ctx_tree)),
                                default_expanded_ids: vec![
                                    "folder:all".to_string(),
                                    "folder:imported".to_string(),
                                    "folder:images".to_string(),
                                    "folder:videos".to_string(),
                                    "folder:audio".to_string(),
                                    "folder:docs".to_string(),
                                ],
                                selected_id: tree_selected,
                                nodes: tree_nodes,
                                on_select_node: move |node_id: String| {
                                    if let Some(fid) = node_id.strip_prefix("folder:") {
                                        active_folder.set(fid.to_string());
                                        if fid != "all" {
                                            if let Some(first_in_folder) =
                                                entries.read().iter().find(|e| e.folder_id == fid)
                                            {
                                                selected_file_id.set(first_in_folder.source.id.clone());
                                            }
                                        }
                                    } else {
                                        selected_file_id.set(node_id);
                                    }
                                },
                            }
                        },
                        second: rsx! {
                            ListView {
                                searchable: true,
                                sortable: true,
                                show_layout_switcher: true,
                                multi_select: true,
                                selected_ids: multi_ids(),
                                on_selection_change: Some(EventHandler::new(move |ids| multi_ids.set(ids))),
                                context_items: ctx_menu,
                                on_context_action: Some(EventHandler::new(handle_ctx_list)),
                                layout: ListViewLayout::List,
                                items: folder_items,
                                selected_id: Some(cur_file),
                                on_select: move |id| selected_file_id.set(id),
                            }
                        },
                    }

                    MediaPreviewer {
                        source: active_source,
                        height_px: 340.0,
                        position_label: pos_label,
                        has_prev,
                        has_next,
                        on_prev: Some(EventHandler::new(move |_| {
                            if let Some(ref pid) = prev_id {
                                selected_file_id.set(pid.clone());
                            }
                        })),
                        on_next: Some(EventHandler::new(move |_| {
                            if let Some(ref nid) = next_id {
                                selected_file_id.set(nid.clone());
                            }
                        })),
                        on_drop_files: Some(EventHandler::new(handle_drop_preview)),
                    }
                }
            }
        }

        ModalDialog {
            is_open: props_rows.is_some(),
            title: props_rows
                .as_ref()
                .map(|(t, _)| t.clone())
                .unwrap_or_else(|| "Properties".to_string()),
            icon: Some(IconName::Info),
            on_close: move |_| props_target_id.set(None),
            on_dismiss: Some(EventHandler::new(move |_| props_target_id.set(None))),
            if let Some((_, rows)) = props_rows {
                PropertyList { entries: rows }
            }
        }
    }
}
