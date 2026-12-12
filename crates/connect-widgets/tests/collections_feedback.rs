use connect_widgets::{
    build_sparkline_paths, cap_active_toasts, clamp_column_width, collect_tree_folder_ids,
    compute_gauge_arc_path, compute_radar_polygon_points, compute_radar_vertex,
    compute_diff_mask, compute_match_mask, compute_storage_fractions, decode_ascii_byte,
    detect_magic_signature, detect_media_kind, filter_tree_nodes, find_pattern_in_slice,
    format_hex_offset, format_media_timestamp, group_property_rows, inspect_bytes_at,
    matches_filter_criteria, paginate_slice_bounds, parse_approx_bytes, parse_delimited_table, parse_hex_offset_input, parse_hex_or_ascii_pattern,
    parse_json_str, scan_json_window_outline, transfer_selected_ids, AudioPlayer, Avatar,
    AvatarGroup, BadgeSeverity, BeforeAfterSlider, ColumnAlign, ConnectThemeProvider, DataTable,
    EmptyState, FileDropzone, FilterCriterion, FilterFieldDef, FilterOperator, FilterPillBar,
    FlyoutMenuItem, GaugeMeter, HexViewer, IconName, ImageViewer, InfoBadge, InfoBar,
    JsonPreviewKind, JsonTreeInspector, LargeJsonOutlineView, ListItem, ListView, ListViewLayout,
    MasterDetailView, MasterItem, MediaKind, MediaPreviewer, MediaSource,
    NotificationCenterPopover, PresenceStatus, ProgressBar, ProgressRing, PropGridRow,
    PropertyEntry, PropertyGridEditor, PropertyList, RadarAxis, RadarSeries, RadarSpiderChart,
    Skeleton, SparkBarItem, SparkBarList, Sparkline, StatCard, StatusSeverity, StorageMeter,
    StorageSegment, TableCell, TableColumn, TableRow, TagChip, TextDataViewer, Timeline,
    TimelineItem, ToastMessage, ToastPlacement, ToastProvider, ToastVariant, Toaster, TransferItem,
    TransferList, TreeNode, TreeView, TrendDirection, VideoPlayer, Icon, use_toast,
    MAX_VISIBLE_TOASTS,
};
use dioxus::prelude::*;

#[component]
fn CollectionsFeedbackProbe() -> Element {
    rsx! {
        ConnectThemeProvider {
            ToastProvider {
                DataTable {
                    selectable: true,
                    resizable_columns: true,
                    page_size: Some(5),
                    selected_row_ids: vec!["1".to_string()],
                    columns: vec![
                        TableColumn::new("name", "Component", true).with_width(180.0).pinned_left(),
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
                    searchable: true,
                    show_toolbar: true,
                    context_items: vec![FlyoutMenuItem::new("props", "Properties")],
                    default_expanded_ids: vec!["src".to_string()],
                    selected_id: Some("win".to_string()),
                    on_select_node: move |_| {},
                    nodes: vec![TreeNode::new("src", "src")
                        .with_icon(IconName::Folder)
                        .with_badge("1")
                        .with_children(vec![TreeNode::new("win", "windows.rs")
                            .with_icon(IconName::FileCode)
                            .with_meta("12 KB")])],
                }
                ListView {
                    searchable: true,
                    sortable: true,
                    multi_select: true,
                    selected_ids: vec!["m1".to_string()],
                    show_layout_switcher: true,
                    context_items: vec![FlyoutMenuItem::new("props", "Properties")],
                    layout: ListViewLayout::Grid,
                    selected_id: Some("m1".to_string()),
                    on_select: move |_| {},
                    items: vec![ListItem::new("m1", "Sarah Lydia")
                        .with_subtitle("Design Systems Lead")
                        .with_meta("12 KB")
                        .with_avatar("Sarah Lydia", PresenceStatus::Online)],
                }
                HexViewer {
                    bytes: b"MZ\x90\x00Hello HxD!\x00\xFF".to_vec(),
                    base_offset: 0_u64,
                    total_size: 2_147_483_648_u64,
                    title: Some("archive.bin".to_string()),
                }
                LargeJsonOutlineView {
                    chunk: "{\n  \"cluster\": \"ap-southeast-1\",\n  \"shards\": 128,\n  \"healthy\": true\n}".to_string(),
                }
                ImageViewer {
                    src: "data:image/png;base64,iVBORw0KGgo=".to_string(),
                    title: Some("diagram.png".to_string()),
                    meta: Some("640x360".to_string()),
                }
                TextDataViewer {
                    content: "Name,Score\nAlpha,98\nBeta,92".to_string(),
                    title: Some("scores.csv".to_string()),
                    format: "csv".to_string(),
                }
                TextDataViewer {
                    content: "{\"ready\":true}".to_string(),
                    title: Some("state.json".to_string()),
                    format: "json".to_string(),
                }
                TextDataViewer {
                    content: "# Studio Heading\n- Fast".to_string(),
                    title: Some("guide.md".to_string()),
                    format: "md".to_string(),
                }
                VideoPlayer {
                    src: "/cwmedia/demo.mp4".to_string(),
                    title: Some("demo.mp4".to_string()),
                }
                AudioPlayer {
                    src: "/cwmedia/chime.wav".to_string(),
                    title: "chime.wav".to_string(),
                    subtitle: Some("22.05 kHz PCM".to_string()),
                }
                MediaPreviewer {
                    source: Some(MediaSource::new(
                        "t1",
                        "notes.txt",
                        MediaKind::Text {
                            format: "txt".to_string(),
                        },
                        "Hello ConnectWidgets",
                    )),
                }
                TagChip { label: "Selected Tag".to_string(), selected: true }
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
                PropertyList {
                    title: Some("Inspector Metadata".to_string()),
                    entries: vec![
                        PropertyEntry::new("pkg", "Package", "connect-widgets").mono().copyable(),
                        PropertyEntry::new("tier", "Stability", "Verified").with_badge(BadgeSeverity::Success),
                    ],
                }
                StatCard {
                    title: "Patch Latency".to_string(),
                    value: "1.8 ms".to_string(),
                    delta: Some("+18%".to_string()),
                    trend: TrendDirection::Up,
                    sparkline: Some(vec![10.0, 20.0, 18.0, 32.0]),
                }
                Sparkline { data: vec![4.0, 8.0, 6.0, 12.0] }
                Timeline {
                    items: vec![
                        TimelineItem::new("t1", "Release Tagged", "Just now")
                            .with_description("Cross-platform targets verified."),
                    ],
                }
                NotificationCenterPopover {}
                BeforeAfterSlider {
                    split_pct: 55.0,
                    before_label: "Wireframe".to_string(),
                    after_label: "Rendered".to_string(),
                    before_slot: rsx! { div { "Before Layer" } },
                    after_slot: rsx! { div { "After Layer" } },
                }
                GaugeMeter {
                    label: "VRAM Pool".to_string(),
                    value: 82.5,
                    unit: "%".to_string(),
                }
                FilterPillBar {
                    fields: vec![FilterFieldDef::new("status", "Status")],
                    criteria: vec![FilterCriterion::new(
                        "c1",
                        "status",
                        "Status",
                        FilterOperator::Equals,
                        "Active",
                    )],
                    on_change: move |_| {},
                }
                MasterDetailView {
                    items: vec![MasterItem::new("m-1", "WinRT Accent Watcher")],
                    selected_id: Some("m-1".to_string()),
                    on_select: move |_| {},
                    div { "Detail Inspector Content" }
                }
                JsonTreeInspector {
                    json_source: "{\"ok\":true,\"items\":[1,2]}".to_string(),
                }
                TransferList {
                    available: vec![TransferItem::new("a", "Target A")],
                    assigned: vec![TransferItem::new("b", "Target B")],
                    on_change: move |_| {},
                }
                RadarSpiderChart {
                    title: Some("Spider Profile".to_string()),
                    axes: vec![
                        RadarAxis::new("fps", "FPS", 100.0),
                        RadarAxis::new("mem", "RAM", 100.0),
                        RadarAxis::new("gpu", "GPU", 100.0),
                        RadarAxis::new("wasm", "WASM", 100.0),
                    ],
                    series: vec![RadarSeries::new("s1", "Turbo", vec![90.0, 80.0, 85.0, 95.0], "#38bdf8")],
                }
                SparkBarList {
                    title: Some("Pass Timings".to_string()),
                    items: vec![
                        SparkBarItem::new("p1", "Blur Pass", 1.5, "1.5 ms"),
                        SparkBarItem::new("p2", "SVG Batch", 0.75, "0.75 ms"),
                    ],
                }
                StorageMeter {
                    segments: vec![StorageSegment::new("tex", "Textures", 2048.0, "#38bdf8")],
                    capacity_mb: 4096.0,
                }
                PropertyGridEditor {
                    rows: vec![
                        PropGridRow::bool("b", "Optics", "HDR", true),
                        PropGridRow::number("n", "Optics", "IOR", 1.4, 1.0, 2.0, 0.1),
                    ],
                    on_change: move |_| {},
                }
            }
        }
    }
}

#[test]
fn caps_visible_toast_stack_to_three_and_marks_overflow_exiting() {
    assert_eq!(MAX_VISIBLE_TOASTS, 3);
    let mut stack = vec![
        ToastMessage {
            id: 1,
            title: "First".into(),
            description: None,
            severity: StatusSeverity::Informational,
            action_label: None,
            exiting: false,
        },
        ToastMessage {
            id: 2,
            title: "Second".into(),
            description: None,
            severity: StatusSeverity::Success,
            action_label: None,
            exiting: false,
        },
        ToastMessage {
            id: 3,
            title: "Third".into(),
            description: None,
            severity: StatusSeverity::Warning,
            action_label: None,
            exiting: false,
        },
    ];
    cap_active_toasts(&mut stack, MAX_VISIBLE_TOASTS);
    assert!(stack[0].exiting);
    assert_eq!(stack.iter().filter(|t| !t.exiting).count(), 2);
}

#[test]
fn synthesizes_svg_sparkline_geometry() {
    let (line, area) = build_sparkline_paths(&[10.0, 20.0, 30.0], 100.0, 40.0, 4.0);
    assert!(line.starts_with("M 4.0 "));
    assert!(line.contains(" L 50.0 "));
    assert!(area.ends_with(" Z"));

    let (empty_l, empty_a) = build_sparkline_paths(&[], 100.0, 40.0, 4.0);
    assert!(empty_l.is_empty());
    assert!(empty_a.is_empty());
}

#[test]
fn renders_collections_and_feedback_controls() {
    let mut vdom = VirtualDom::new(CollectionsFeedbackProbe);
    vdom.rebuild_in_place();
    let html = dioxus_ssr::render(&vdom);
    assert!(html.contains("ResizableWindow"));
    assert!(html.contains("cw-col-resizer"));
    assert!(html.contains("cw-col-pin-left"));
    assert!(html.contains("1–1 of 1"));
    assert_eq!(clamp_column_width(160.0, -200.0, 84.0), 84.0);
    assert_eq!(paginate_slice_bounds(25, 2, 10), (10, 20, 3));
    assert_eq!(paginate_slice_bounds(25, 9, 10), (20, 25, 3));
    assert!(html.contains("windows.rs"));
    assert!(!html.contains("title=\"Item actions\""));
    assert!(html.contains("Sarah Lydia"));
    assert!(html.contains("Verification Passed"));
    assert!(html.contains("64%"));
    assert!(html.contains("+1"));
    assert!(html.contains("Inspector Metadata"));
    assert!(html.contains("Patch Latency"));
    assert!(html.contains("Release Tagged"));
    assert!(html.contains("cw-toast-stack"));
    assert!(html.contains("Before and after visual comparison"));
    assert!(html.contains("clip-path:inset(0 45.00% 0 0)"));
    assert!(html.contains("VRAM Pool"));
    assert!(html.contains("82.5%"));
    assert!(compute_gauge_arc_path(0.5, 80.0, 74.0, 60.0).starts_with("M "));
    assert!(html.contains("Structured query filters"));
    assert!(html.contains("Detail Inspector Content"));

    let crits = vec![FilterCriterion::new(
        "c1",
        "plat",
        "Platform",
        FilterOperator::StartsWith,
        "Win",
    )];
    assert!(matches_filter_criteria(&crits, |_| "Windows".to_string()));
    assert!(!matches_filter_criteria(&crits, |_| "Android".to_string()));
    assert!(parse_json_str("{\"x\":[1,\"hi\",false,null]}").is_ok());
    let mut av = vec![TransferItem::new("1", "One")];
    let mut asg = Vec::new();
    transfer_selected_ids(&mut av, &mut asg, &["1".to_string()], true);
    assert!(av.is_empty() && asg.len() == 1);
    assert!(html.contains("JSON State Tree"));
    assert!(html.contains("Target A"));
    assert!(html.contains("Spider Profile"));
    assert!(html.contains("Pass Timings"));
    assert!(html.contains("Blur Pass"));

    let (top_x, top_y) = compute_radar_vertex(100.0, 100.0, 50.0, 0, 4, 1.0);
    assert!((top_x - 100.0).abs() < 1e-4 && (top_y - 50.0).abs() < 1e-4);
    let axes = vec![
        RadarAxis::new("a", "A", 100.0),
        RadarAxis::new("b", "B", 100.0),
        RadarAxis::new("c", "C", 100.0),
    ];
    let poly = compute_radar_polygon_points(100.0, 100.0, 40.0, &axes, &[100.0, 50.0, 100.0]);
    assert_eq!(poly.split_whitespace().count(), 3);

    let (fracs, free_mb) =
        compute_storage_fractions(&[StorageSegment::new("s1", "Tex", 1024.0, "#fff")], 4096.0);
    assert!((fracs[0].1 - 25.0).abs() < 1e-4 && (free_mb - 3072.0).abs() < 1e-4);
    let grp = group_property_rows(&[
        PropGridRow::bool("a", "G1", "A", true),
        PropGridRow::bool("b", "G2", "B", false),
        PropGridRow::bool("c", "G1", "C", true),
    ]);
    assert_eq!(grp.len(), 2);
    assert_eq!(grp[0].1, vec![0, 2]);
    assert!(html.contains("VRAM &amp; Asset Allocation") || html.contains("VRAM & Asset Allocation"));
    assert!(html.contains("Object Inspector"));
    assert!(html.contains("diagram.png"));
    assert!(html.contains("scores.csv"));
    assert!(html.contains("state.json"));
    assert!(html.contains("Studio Heading"));
    assert!(html.contains("demo.mp4"));
    assert!(html.contains("chime.wav"));
    assert!(html.contains("Hello ConnectWidgets"));
    assert!(html.contains("data-layout=\"grid\""));

    let sample_tree = vec![TreeNode::new("root", "Root").with_children(vec![
        TreeNode::new("img", "hero.png"),
        TreeNode::new("vid", "intro.mp4"),
    ])];
    assert_eq!(collect_tree_folder_ids(&sample_tree), vec!["root".to_string()]);
    let filtered = filter_tree_nodes(&sample_tree, "mp4");
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].children.len(), 1);

    let (hdrs, rows) = parse_delimited_table("ColA,ColB\n10,20", ',');
    assert_eq!(hdrs, vec!["ColA", "ColB"]);
    assert_eq!(rows, vec![vec!["10".to_string(), "20".to_string()]]);
    assert_eq!(format_media_timestamp(125.9), "02:05");
    assert_eq!(detect_media_kind("clip.mp4"), MediaKind::Video);
    assert_eq!(detect_media_kind("movie.mkv"), MediaKind::Video);
    assert_eq!(detect_media_kind("notepad.exe"), MediaKind::Binary);
    assert_eq!(detect_media_kind("track.wav"), MediaKind::Audio);
    assert_eq!(detect_media_kind("photo.jpg"), MediaKind::Image);
    assert_eq!(
        detect_media_kind("metrics.csv"),
        MediaKind::Text {
            format: "csv".to_string()
        }
    );

    assert!(html.contains("archive.bin"));
    assert!(html.contains("Offset(h)"));
    assert!(html.contains("Decoded text"));
    assert!(html.contains("ap-southeast-1"));
    assert_eq!(parse_hex_offset_input("0x1A2B"), Some(0x1A2B));
    assert_eq!(parse_hex_offset_input("FF00h"), Some(0xFF00));
    assert_eq!(parse_hex_offset_input("4096"), Some(4096));
    assert_eq!(format_hex_offset(0x20, 4096), "00000020");
    assert_eq!(format_hex_offset(0x1_0000_0020, 0x2_0000_0000), "0100000020");
    assert_eq!(decode_ascii_byte(b'A'), 'A');
    assert_eq!(decode_ascii_byte(0x00), '.');
    assert_eq!(parse_approx_bytes("2.00 GB"), 2_u64 * 1024 * 1024 * 1024);

    let outline = scan_json_window_outline(
        "  \"service\": \"gateway\",\n  \"latency_ms\": 1.4,\n  \"active\": true,\n  \"items\": [\n",
        64,
    );
    assert_eq!(outline.len(), 4);
    assert_eq!(outline[0].key.as_deref(), Some("service"));
    assert_eq!(outline[0].kind, JsonPreviewKind::String);
    assert_eq!(outline[1].kind, JsonPreviewKind::Number);
    assert_eq!(outline[2].kind, JsonPreviewKind::Bool);
    assert_eq!(outline[3].kind, JsonPreviewKind::Array);

    assert_eq!(parse_hex_or_ascii_pattern("4D 5A 90"), vec![0x4D, 0x5A, 0x90]);
    assert_eq!(parse_hex_or_ascii_pattern("0x89504E47"), vec![0x89, 0x50, 0x4E, 0x47]);
    assert_eq!(parse_hex_or_ascii_pattern("ftyp"), b"ftyp".to_vec());
    assert_eq!(find_pattern_in_slice(b"xxMZyyMZ", b"MZ", 3), Some(6));
    assert_eq!(find_pattern_in_slice(b"MZxxxx", b"MZ", 2), Some(0));
    let (mmask, mcnt) = compute_match_mask(b"aMZba", b"MZ");
    assert_eq!(mcnt, 1);
    assert_eq!(mmask, vec![false, true, true, false, false]);
    let (dmask, dcnt) = compute_diff_mask(&[0x10, 0x20, 0x30], &[0x10, 0x99, 0x30]);
    assert_eq!(dcnt, 1);
    assert_eq!(dmask, vec![false, true, false]);
    assert_eq!(detect_magic_signature(b"\x89PNG\r\n\x1a\n"), Some("PNG"));
    assert_eq!(detect_magic_signature(b"MZ\x90\x00"), Some("PE/EXE"));
    assert_eq!(detect_magic_signature(b"\x1A\x45\xDF\xA3"), Some("MKV/EBML"));
    let le = inspect_bytes_at(&[0x01, 0x02, 0x03, 0x04], 0, false).expect("le");
    let be = inspect_bytes_at(&[0x01, 0x02, 0x03, 0x04], 0, true).expect("be");
    assert_eq!(le.i32_val, Some(0x0403_0201));
    assert_eq!(be.i32_val, Some(0x0102_0304));
}

#[test]
fn renders_centered_compact_toaster_and_material_symbols() {
    #[component]
    fn ToasterTrigger() -> Element {
        let mut toast = use_toast();
        use_hook(move || {
            toast.push("Saved worldmap.json", None, StatusSeverity::Success);
            toast.push("Synced preview", None, StatusSeverity::Informational);
            toast.push("Unsaved edits", None, StatusSeverity::Warning);
            toast.push(
                "Load failed",
                Some("Invalid JSON format".to_string()),
                StatusSeverity::Error,
            );
        });
        rsx! {
            Icon { name: IconName::Hand, size: 19 }
            Icon { name: IconName::Mountain, size: 19 }
            Icon { name: IconName::Cloud, size: 19 }
            Icon { name: IconName::KidStar, size: 19 }
        }
    }

    #[component]
    fn ToasterProbe() -> Element {
        rsx! {
            ConnectThemeProvider {
                Toaster {
                    bottom_offset_px: Some(38),
                    ToasterTrigger {}
                }
            }
        }
    }

    assert_eq!(ToastPlacement::BottomCenter.as_attr(), "bottom-center");
    assert_eq!(ToastVariant::Compact.as_attr(), "compact");

    let mut vdom = VirtualDom::new(ToasterProbe);
    vdom.rebuild_in_place();
    let html = dioxus_ssr::render(&vdom);
    assert!(html.contains("data-placement=\"bottom-center\""));
    assert!(html.contains("data-variant=\"compact\""));
    assert!(html.contains("bottom:calc(38px + var(--cw-safe-bottom, 0px));"));
    assert!(html.contains("cw-toaster-item"));
    assert!(html.contains("cw-toaster-msg-only"));
    assert!(html.contains("Saved worldmap.json"));
    assert!(html.contains("cw-toaster-title"));
    assert!(html.contains("Invalid JSON format"));
    assert!(html.contains("color:var(--cw-status-success);"));
    assert!(html.contains("color:var(--cw-status-info);"));
    assert!(html.contains("color:var(--cw-status-warning);"));
    assert!(html.contains("color:var(--cw-status-danger);"));
    assert!(html.contains("viewBox=\"0 -960 960 960\""));
}
