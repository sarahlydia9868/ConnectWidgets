use connect_widgets::{
    BadgeSeverity, IconName, ListItem, ListView, ListViewLayout, MediaKind, MediaPreviewer,
    TreeNode, TreeView,
};
use dioxus::prelude::*;

use super::media_samples::{discover_explorer_entries, use_sample_media_server, ExplorerEntry};
use crate::sample_card::{ControlSampleCard, SampleGrid};

fn severity_for_kind(kind: &MediaKind) -> BadgeSeverity {
    match kind {
        MediaKind::Image => BadgeSeverity::Accent,
        MediaKind::Video => BadgeSeverity::Success,
        MediaKind::Audio => BadgeSeverity::Caution,
        MediaKind::Text { .. } => BadgeSeverity::Neutral,
        MediaKind::Binary => BadgeSeverity::Neutral,
    }
}

fn build_folder_tree(entries: &[ExplorerEntry]) -> Vec<TreeNode> {
    let groups = [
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
    let entries = use_hook(discover_explorer_entries);
    use_sample_media_server(&entries);

    let default_file_id = entries
        .first()
        .map(|e| e.source.id.clone())
        .unwrap_or_default();

    let mut active_folder = use_signal(|| "all".to_string());
    let mut selected_file_id = use_signal(|| default_file_id);

    let tree_nodes = build_folder_tree(&entries);
    let cur_folder = active_folder();
    let cur_file = selected_file_id();

    let folder_items: Vec<ListItem> = entries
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

    let active_source = entries
        .iter()
        .find(|e| e.source.id == cur_file)
        .map(|e| e.source.clone());

    let tree_selected = if entries.iter().any(|e| e.source.id == cur_file) {
        Some(cur_file.clone())
    } else {
        Some(format!("folder:{cur_folder}"))
    };

    let entries_for_tree = entries.clone();

    rsx! {
        SampleGrid {
            ControlSampleCard {
                full_span: true,
                title: "TreeView, ListView & MediaPreviewer".to_string(),
                code: "TreeView { searchable: true, show_toolbar: true, nodes, selected_id, on_select_node }\nListView { searchable: true, show_layout_switcher: true, layout: ListViewLayout::List, items, selected_id, on_select }\nMediaPreviewer { source: active_source, height_px: 320.0 }".to_string(),
                div {
                    class: "cw-stack-md cw-w-full",
                    div {
                        class: "cw-grid-2",
                        TreeView {
                            searchable: true,
                            show_toolbar: true,
                            default_expanded_ids: vec![
                                "folder:all".to_string(),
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
                                            entries_for_tree.iter().find(|e| e.folder_id == fid)
                                        {
                                            selected_file_id.set(first_in_folder.source.id.clone());
                                        }
                                    }
                                } else {
                                    selected_file_id.set(node_id);
                                }
                            },
                        }

                        ListView {
                            searchable: true,
                            show_layout_switcher: true,
                            layout: ListViewLayout::List,
                            items: folder_items,
                            selected_id: Some(cur_file),
                            on_select: move |id| selected_file_id.set(id),
                        }
                    }

                    MediaPreviewer {
                        source: active_source,
                        height_px: 340.0,
                    }
                }
            }
        }
    }
}
