use connect_widgets::{
    Avatar, AvatarGroup, BadgeSeverity, ColumnAlign, ConnectThemeProvider, DataTable, EmptyState,
    FileDropzone, IconName, InfoBadge, InfoBar, ListItem, ListView, PresenceStatus, ProgressBar,
    ProgressRing, Skeleton, StatusSeverity, TableCell, TableColumn, TableRow, TagChip,
    ToastProvider, TreeNode, TreeView,
};
use dioxus::prelude::*;

#[component]
fn CollectionsFeedbackProbe() -> Element {
    rsx! {
        ConnectThemeProvider {
            ToastProvider {
                DataTable {
                    selectable: true,
                    selected_row_ids: vec!["1".to_string()],
                    columns: vec![
                        TableColumn::new("name", "Component", true),
                        TableColumn::new("size", "Gzip Size", true).with_align(ColumnAlign::Right),
                        TableColumn::new("status", "Channel", false).with_align(ColumnAlign::Center),
                    ],
                    rows: vec![TableRow {
                        id: "1".to_string(),
                        cells: vec![
                            TableCell::plain("ResizableWindow").bold(),
                            TableCell::plain("4.4 kB").mono(),
                            TableCell::badge("Stable", BadgeSeverity::Success),
                        ],
                    }],
                }
                TreeView {
                    default_expanded_ids: vec!["src".to_string()],
                    selected_id: Some("win".to_string()),
                    on_select_node: move |_| {},
                    nodes: vec![TreeNode::new("src", "src")
                        .with_icon(IconName::Folder)
                        .with_children(vec![TreeNode::new("win", "windows.rs").with_icon(IconName::FileCode)])],
                }
                ListView {
                    selected_id: Some("m1".to_string()),
                    on_select: move |_| {},
                    items: vec![ListItem::new("m1", "Sarah Lydia")
                        .with_subtitle("Design Systems Lead")
                        .with_avatar("Sarah Lydia", PresenceStatus::Online)],
                }
                TagChip { label: "Frosted Glass".to_string(), selected: true }
                InfoBar {
                    severity: StatusSeverity::Success,
                    title: "Verification Passed".to_string(),
                    message: "All checks green.".to_string(),
                }
                InfoBadge { value: "14".to_string(), severity: BadgeSeverity::Accent }
                ProgressBar {
                    label: Some("Asset Compilation".to_string()),
                    value: 64.0,
                    show_value_label: true,
                }
                ProgressRing { value: 64.0, size_px: 42 }
                Avatar { name: "Sarah Lydia".to_string(), status: Some(PresenceStatus::Online) }
                AvatarGroup {
                    names: vec![
                        "Sarah Lydia".to_string(),
                        "Alex Morgan".to_string(),
                        "Devon Park".to_string(),
                        "Samira Khan".to_string(),
                    ],
                    max: 3,
                }
                Skeleton { style: "height:14px;width:120px;".to_string() }
                EmptyState {
                    icon: Some(IconName::Inbox),
                    title: "No Queued Jobs".to_string(),
                    description: "Drop an archive to begin.".to_string(),
                }
                FileDropzone { on_file_selected: move |_| {} }
            }
        }
    }
}

#[test]
fn renders_collections_and_feedback_controls() {
    let mut vdom = VirtualDom::new(CollectionsFeedbackProbe);
    vdom.rebuild_in_place();
    let html = dioxus_ssr::render(&vdom);
    assert!(html.contains("ResizableWindow"));
    assert!(html.contains("windows.rs"));
    assert!(html.contains("Sarah Lydia"));
    assert!(html.contains("Verification Passed"));
    assert!(html.contains("64%"));
    assert!(html.contains("+1"));
}
