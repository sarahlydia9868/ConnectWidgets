# Data Views, Charts & Feedback (`data`, `feedback`)

## Tables, Trees & Inspectors (`data`)

- `DataTable`: Sortable, selectable, resizable, sticky-column, paginated, and virtualized table:
  ```rust
  DataTable {
      selectable: true,
      resizable_columns: true,
      page_size: Some(25),              // Or virtual_row_height: Some(42.0) + viewport_height_px: Some(360.0)
      selected_row_ids: selected_ids(),
      on_selection_change: Some(EventHandler::new(move |ids| selected_ids.set(ids))),
      columns: vec![
          TableColumn::new("name", "Name", true).with_width(180.0).pinned_left(),
          TableColumn::new("status", "Status", false).with_align(ColumnAlign::Center),
      ],
      rows: vec![TableRow {
          id: "r1".into(),
          cells: vec![
              TableCell::plain("Worker A").bold(),
              TableCell::badge("Online", BadgeSeverity::Success),
          ],
      }],
  }
  ```
- `PropertyList`: Read-only key-value rows (`entries: Vec<PropertyEntry>` with `.mono()`, `.copyable()`, `.with_badge(...)`).
- `PropertyGridEditor`: Editable grouped inspector (`rows: Vec<PropGridRow>`, `on_change: EventHandler<Vec<PropGridRow>>`).
- `FilterPillBar` & `matches_filter_criteria`: Multi-clause query pills (`fields: Vec<FilterFieldDef>`, `criteria: Vec<FilterCriterion>`, `on_change`).
- `MasterDetailView`: Split list + detail pane (`items: Vec<MasterItem>`, `selected_id: Option<String>`, `on_select`, `children`).
- `JsonTreeInspector`: Collapsible syntax-colored JSON viewer (`title: String`, `json_source: String`).
- `TransferList`: Dual-list shuttle (`available: Vec<TransferItem>`, `assigned: Vec<TransferItem>`, `on_change`).
- `KanbanBoard`: Cross-column drag-and-drop board (`columns: Vec<KanbanColumn>`, `on_change: Option<EventHandler<Vec<KanbanColumn>>>`).
- `TreeView`: Hierarchical explorer (`nodes: Vec<TreeNode>` with `.with_meta(...)`, `.with_badge(...)`, `searchable: bool`, `show_toolbar: bool`, `show_guides: bool`, `context_items: Vec<FlyoutMenuItem>`, `on_context_action`, plus `filter_tree_nodes` & `collect_tree_folder_ids`).
- `ListView`: Multi-layout explorer list (`items: Vec<ListItem>` with `.with_icon(...)`, `.with_meta(...)`, `.with_badge(...)`, `layout: ListViewLayout::{List, Compact, Grid}`, `searchable: bool`, `sortable: bool`, `multi_select: bool`, `selected_ids: Vec<String>`, `on_selection_change`, `show_layout_switcher: bool`, `context_items`, `on_context_action`) and `TagChip` (`label`, `on_remove`).
- `MediaPreviewer`: Unified multi-format file viewer (`source: Option<MediaSource>`, `position_label`, `has_prev`, `has_next`, `on_prev`, `on_next`, `on_seek_offset`, `on_search_pattern`, `on_drop_files`, `detect_media_kind`), backed by standalone `HexViewer` (HxD 3-column offset/hex/ASCII inspector with 64-bit jump, chunked Hex/ASCII pattern search, offset bookmarks, and pinned window `Diff` comparison for 1 GB–2 GB+ & binary files), `LargeJsonOutlineView` (O(N) mid-file outline scanner for 100 MB+ JSON windows), `ImageViewer` (zoom/pan/rotate/checkerboard), `TextDataViewer` (line numbers, filter, CSV `Table`, JSON `Tree`/`Outline`, Markdown `Rendered`, and 64-bit window paging), `VideoPlayer` (MP4/MKV/WebM timeline/speed/loop/volume/fullscreen), and `AudioPlayer` (animated EQ bars + transport).
- `LogConsoleViewer` & `VirtualScrollList`: Windowed 60 FPS virtualized list (`entries: Vec<VirtualLogEntry>`, `viewport_height_px: f64`).

## Charts, Meters & Telemetry (`data`)

- `LineAreaChart`: `points: Vec<ChartPoint>`, `title: Option<String>`, `unit: String`.
- `BarChart`: `bars: Vec<ChartPoint>`, `title: Option<String>`, `unit: String`.
- `DonutChart`: `slices: Vec<DonutSlice>`, `title: Option<String>`, `center_label: Option<String>`.
- `GaugeMeter`: `label: String`, `value: f64`, `min: f64`, `max: f64`, `unit: String`.
- `RadarSpiderChart`: `axes: Vec<RadarAxis>`, `series: Vec<RadarSeries>`, `size_px: u32`.
- `SparkBarList`: `items: Vec<SparkBarItem>`, `selected_id: Option<String>`, `on_select`.
- `StorageMeter`: `segments: Vec<StorageSegment>`, `capacity_mb: f64`.
- `StatCard` (with inline `sparkline: Option<Vec<f64>>`), `Sparkline`, and `Timeline` (`items: Vec<TimelineItem>`).

## Toasts, Notifications & Status (`feedback`)

- `ToastProvider` & `use_toast()`:
  ```rust
  let mut toast = use_toast();
  toast.push("Build Complete", Some("0 warnings".into()), StatusSeverity::Success);
  toast.push_with_action("Exported", None, StatusSeverity::Informational, Some("Open".into()));
  ```
- `NotificationCenterPopover`: Grouped notification inbox (`is_open`, `items: Vec<NotificationEntry>`, `on_mark_all_read`, `on_clear_all`, `on_dismiss_item`, `on_close`).
- `InfoBar`: Inline banner (`severity: StatusSeverity`, `title: String`, `message: String`, `action: Option<Element>`).
- `InfoBadge`: Compact pill (`value: String`, `severity: BadgeSeverity`).
- `ProgressBar` (`value: f64`, `indeterminate: bool`) & `ProgressRing` (`value: f64`, `indeterminate: bool`, `size_px: u32`, `label: Option<String>`).
- `Avatar` & `AvatarGroup` (`name: String`, `status: PresenceStatus`), `Skeleton`, `EmptyState`, `FileDropzone`, and `BeforeAfterSlider` (`split_pct: f64`, `before_slot`, `after_slot`).
