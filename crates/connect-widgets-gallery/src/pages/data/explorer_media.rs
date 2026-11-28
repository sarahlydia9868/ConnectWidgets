use std::path::{Path, PathBuf};
use std::sync::Arc;

use connect_widgets::{
    use_toast, BadgeSeverity, BreadcrumbBar, FlyoutMenuItem, Icon, IconName, ListItem, ListView,
    ListViewLayout, MediaKind, MediaPreviewer, ModalDialog, PropertyList, ResizableSplitPane,
    StatusSeverity, ToastContext, TreeView,
};
use dioxus::html::{FileEngine, HasFileData};
use dioxus::prelude::*;

use super::file_importer::{
    build_entry_properties, build_explorer_tree, build_path_breadcrumbs, import_files_from_engine,
    scan_directory_shallow, search_entry_pattern_on_disk, seek_entry_window,
};
use super::media_samples::{discover_explorer_entries, ExplorerEntry};
use super::media_server::use_sample_media_server;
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

#[allow(clippy::too_many_arguments)]
fn apply_lazy_dir(
    dir: &Path,
    mut entries: Signal<Vec<ExplorerEntry>>,
    mut current_dir: Signal<Option<PathBuf>>,
    mut subdirs: Signal<Vec<(String, PathBuf)>>,
    mut active_folder: Signal<String>,
    mut selected_file_id: Signal<String>,
    mut toast: ToastContext,
) {
    let (subs, found) = scan_directory_shallow(dir);
    let sub_cnt = subs.len();
    let file_cnt = found.len();
    let first_fid = found.first().map(|e| e.source.id.clone());
    {
        let mut list = entries.write();
        list.retain(|e| e.folder_id != "direct");
        for item in found.into_iter().rev() {
            list.insert(0, item);
        }
    }
    subdirs.set(subs);
    current_dir.set(Some(dir.to_path_buf()));
    active_folder.set("direct".to_string());
    if let Some(fid) = first_fid {
        selected_file_id.set(fid);
    }
    toast.push(
        "Opened folder",
        Some(format!("{sub_cnt} folders · {file_cnt} files")),
        StatusSeverity::Success,
    );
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
    let mut bar_drag = use_signal(|| false);
    let current_dir: Signal<Option<PathBuf>> = use_signal(|| None);
    let subdirs: Signal<Vec<(String, PathBuf)>> = use_signal(Vec::new);

    let snapshot = entries.read().clone();
    let cur_dir_val = current_dir();
    let subdirs_val = subdirs();
    let breadcrumbs = cur_dir_val
        .as_deref()
        .map(build_path_breadcrumbs)
        .unwrap_or_default();
    let tree_nodes = build_explorer_tree(&snapshot, cur_dir_val.as_deref(), &subdirs_val);
    let cur_folder = active_folder();
    let cur_file = selected_file_id();

    let mut folder_items: Vec<ListItem> = Vec::new();
    if cur_folder == "direct" {
        if let Some(ref d) = cur_dir_val {
            if let Some(parent) = d.parent().filter(|p| !p.as_os_str().is_empty() && *p != d) {
                folder_items.push(
                    ListItem::new(format!("dir:{}", parent.display()), "..")
                        .with_subtitle("Parent folder")
                        .with_icon(IconName::ChevronUp)
                        .with_badge("UP", BadgeSeverity::Neutral),
                );
            }
        }
        for (sname, spath) in &subdirs_val {
            folder_items.push(
                ListItem::new(format!("dir:{}", spath.display()), sname)
                    .with_subtitle(spath.display().to_string())
                    .with_icon(IconName::Folder)
                    .with_badge("DIR", BadgeSeverity::Accent),
            );
        }
    }
    folder_items.extend(
        snapshot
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
            }),
    );

    let folder_ids: Vec<String> = folder_items
        .iter()
        .filter(|i| !i.id.starts_with("dir:"))
        .map(|i| i.id.clone())
        .collect();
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

    let props_rows = props_target_id().and_then(|pid| {
        build_entry_properties(&pid, &snapshot, severity_for_kind)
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
        if let Some(dpath) = target_id.strip_prefix("dir:") {
            if action == "preview" {
                apply_lazy_dir(
                    Path::new(dpath),
                    entries,
                    current_dir,
                    subdirs,
                    active_folder,
                    selected_file_id,
                    toast,
                );
            } else if action == "copy_path" {
                let _ = document::eval(&format!(
                    "if (navigator.clipboard) {{ navigator.clipboard.writeText({dpath:?}).catch(() => {{}}); }}"
                ));
                toast.push("Copied path", Some(dpath.to_string()), StatusSeverity::Success);
            } else if action == "properties" {
                props_target_id.set(Some(target_id));
            }
            return;
        }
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

    let handle_engine = move |(engine, prefer_folder): (Arc<dyn FileEngine>, bool)| {
        let raw_list = engine.files();
        if let Some(dir_hit) = raw_list.iter().find(|r| Path::new(r).is_dir()) {
            apply_lazy_dir(
                Path::new(dir_hit),
                entries,
                current_dir,
                subdirs,
                active_folder,
                selected_file_id,
                toast,
            );
            return;
        }
        if prefer_folder {
            if let Some(parent) = raw_list
                .first()
                .and_then(|r| Path::new(r).parent())
                .filter(|p| p.is_dir())
            {
                apply_lazy_dir(
                    parent,
                    entries,
                    current_dir,
                    subdirs,
                    active_folder,
                    selected_file_id,
                    toast,
                );
                return;
            }
        }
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
                active_folder.set("direct".to_string());
                selected_file_id.set(first_id);
                let msg = if count == 1 {
                    first_name
                } else {
                    format!("{count} items opened")
                };
                toast.push("Opened items", Some(msg), StatusSeverity::Success);
            }
        });
    };

    let is_bar_over = bar_drag();
    let bar_border = if is_bar_over {
        "border:1.5px dashed var(--cw-accent-primary);background:rgba(var(--cw-accent-rgb),0.12);"
    } else {
        "border:1px solid var(--cw-border);background:var(--cw-bg-subtle);"
    };

    rsx! {
        SampleGrid {
            ControlSampleCard {
                full_span: true,
                title: "TreeView, ListView & MediaPreviewer".to_string(),
                code: "BreadcrumbBar { items: breadcrumbs, on_navigate: Some(EventHandler::new(navigate_dir)) }\nResizableSplitPane {\n    first: rsx! { TreeView { searchable: true, context_items, on_context_action, nodes, on_select_node } },\n    second: rsx! { ListView { searchable: true, sortable: true, multi_select: true, show_layout_switcher: true, items, on_select } },\n}\nMediaPreviewer { source: active_source, on_seek_offset, on_search_pattern, on_drop_files }".to_string(),
                div {
                    class: "cw-stack-md cw-w-full",
                    div {
                        class: "cw-row-between",
                        style: "padding:8px 12px;border-radius:12px;{bar_border}transition:all 0.15s ease;",
                        ondragover: move |evt| {
                            evt.prevent_default();
                            bar_drag.set(true);
                        },
                        ondragleave: move |_| bar_drag.set(false),
                        ondrop: move |evt| {
                            evt.prevent_default();
                            bar_drag.set(false);
                            if let Some(eng) = evt.files() {
                                handle_engine((eng, false));
                            }
                        },
                        div {
                            class: "cw-row cw-flex-1",
                            style: "gap:8px;min-width:0;overflow-x:auto;",
                            if !breadcrumbs.is_empty() {
                                Icon { name: IconName::FolderTree, size: 14, class: "cw-text-accent cw-shrink-0".to_string() }
                                BreadcrumbBar {
                                    items: breadcrumbs,
                                    on_navigate: Some(EventHandler::new(move |anc_path: String| {
                                        apply_lazy_dir(
                                            Path::new(&anc_path),
                                            entries,
                                            current_dir,
                                            subdirs,
                                            active_folder,
                                            selected_file_id,
                                            toast,
                                        );
                                    })),
                                }
                            } else {
                                Icon { name: IconName::Upload, size: 15, class: "cw-text-accent cw-shrink-0".to_string() }
                                span {
                                    class: "cw-text-xs cw-text-muted cw-truncate",
                                    "Drop files or folders here, or choose from device"
                                }
                            }
                        }
                        div {
                            class: "cw-row cw-shrink-0",
                            style: "gap:6px;",
                            label {
                                class: "cw-btn cw-btn-sm cw-btn-standard",
                                style: "position:relative;cursor:pointer;",
                                input {
                                    r#type: "file",
                                    multiple: true,
                                    style: "position:absolute;inset:0;opacity:0;cursor:pointer;width:100%;height:100%;",
                                    onchange: move |evt| {
                                        if let Some(eng) = evt.files() {
                                            handle_engine((eng, false));
                                        }
                                    },
                                }
                                Icon { name: IconName::FileCode, size: 13 }
                                span { "Select Files" }
                            }
                            label {
                                class: "cw-btn cw-btn-sm cw-btn-accent",
                                style: "position:relative;cursor:pointer;",
                                input {
                                    r#type: "file",
                                    directory: true,
                                    style: "position:absolute;inset:0;opacity:0;cursor:pointer;width:100%;height:100%;",
                                    onchange: move |evt| {
                                        if let Some(eng) = evt.files() {
                                            handle_engine((eng, true));
                                        }
                                    },
                                }
                                Icon { name: IconName::Folder, size: 13 }
                                span { "Select Folder" }
                            }
                        }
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
                                    "folder:direct".to_string(),
                                    "folder:images".to_string(),
                                    "folder:videos".to_string(),
                                    "folder:audio".to_string(),
                                    "folder:docs".to_string(),
                                    "folder:binary".to_string(),
                                ],
                                selected_id: tree_selected,
                                nodes: tree_nodes,
                                on_select_node: move |node_id: String| {
                                    if let Some(dpath) = node_id.strip_prefix("dir:") {
                                        apply_lazy_dir(
                                            Path::new(dpath),
                                            entries,
                                            current_dir,
                                            subdirs,
                                            active_folder,
                                            selected_file_id,
                                            toast,
                                        );
                                    } else if let Some(fid) = node_id.strip_prefix("folder:") {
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
                                on_select: move |id: String| {
                                    if let Some(dpath) = id.strip_prefix("dir:") {
                                        apply_lazy_dir(
                                            Path::new(dpath),
                                            entries,
                                            current_dir,
                                            subdirs,
                                            active_folder,
                                            selected_file_id,
                                            toast,
                                        );
                                    } else {
                                        selected_file_id.set(id);
                                    }
                                },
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
                        on_seek_offset: Some(EventHandler::new(move |new_off: u64| {
                            let cid = selected_file_id();
                            if let Some(ent) = entries.write().iter_mut().find(|e| e.source.id == cid) {
                                seek_entry_window(ent, new_off);
                            }
                        })),
                        on_search_pattern: Some(EventHandler::new(move |(needle, from_off): (Vec<u8>, u64)| {
                            let cid = selected_file_id();
                            let hit = entries
                                .write()
                                .iter_mut()
                                .find(|e| e.source.id == cid)
                                .and_then(|ent| search_entry_pattern_on_disk(ent, &needle, from_off));
                            if let Some(off) = hit {
                                toast.push(
                                    "Pattern match found",
                                    Some(format!("Offset 0x{off:08X} ({off})")),
                                    StatusSeverity::Success,
                                );
                            } else {
                                toast.push(
                                    "Pattern not found",
                                    Some("Reached scan boundary".to_string()),
                                    StatusSeverity::Informational,
                                );
                            }
                        })),
                        on_drop_files: Some(EventHandler::new(move |eng| handle_engine((eng, false)))),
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
