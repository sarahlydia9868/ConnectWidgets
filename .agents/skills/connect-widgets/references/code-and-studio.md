# Code Views & Creative Studio Controls (`code`, `studio`)

## Code, Markdown & Terminal (`code`)

- `SyntaxCodeEditor`: Editable code buffer with Rust/WGSL highlighting and clickable minimap (`filename: String`, `language: String`, `code: String`, `on_change: Option<EventHandler<String>>`).
- `CodeBlock`: Copyable code block (`language: String`, `code: String`).
- `Kbd`: Keyboard keycap badge (`Kbd { "Ctrl" }`).
- `DiffViewer`: Pure-Rust LCS line diff (`title: Option<String>`, `before: String`, `after: String`, `default_mode: DiffViewMode::{Unified, Split}`).
- `MarkdownPreview`: Live GFM renderer (`markdown: String`).
- `CommandTerminal`: Interactive REPL console with command history (`title: String`, `on_command: EventHandler<String>`).
- `EnvVarEditor`: Key-value environment editor with secret masking (`title: String`, `rows: Vec<EnvVarRow>`, `on_change: EventHandler<Vec<EnvVarRow>>`).

## Undo History & Macros (`studio`)

- `UndoHistoryPanel` & `push_history_branch`: Non-destructive snapshot stack (`entries: Vec<HistoryEntry>`, `cursor: usize`, `on_jump: EventHandler<usize>`).
- `MacroActionStrip`: Batch action triggers (`macros: Vec<MacroActionItem>`, `on_trigger: EventHandler<String>`).

## 2D Canvas, Node Graph & Rigging (`studio`)

- `InteractiveCanvas`: 2D viewport with 8-way resize, corner rotation, edge skew, stationary pivot, rulers, minimap, marquee, and motion paths:
  ```rust
  InteractiveCanvas {
      stage_width: 560.0,
      stage_height: 315.0,
      items: items(),
      selected_id: selected_id(),
      backdrop: CanvasBackdrop::Checkerboard,
      snap_to_guides: true,
      on_select: Some(EventHandler::new(move |id| selected_id.set(id))),
      on_change_items: Some(EventHandler::new(move |next| items.set(next))),
  }
  ```
- `TransformInspector` & `ScrubNumberInput`: Numeric transform scrubbers bound to `TransformValues`.
- `CubicBezierEditor`: Easing curve editor (`value: CubicBezierCurve`, `on_change`).
- `NodeGraphEditor`: Wireable node graph (`nodes: Vec<GraphNode>`, `edges: Vec<GraphEdge>`, `selected_node_ids`, `on_change_nodes`, `on_change_edges`).
- `KeyframeCurveEditor`: 2D time-vs-value curve editor (`duration_secs`, `value_range`, `playhead_time`, `keyframes: Vec<CurveKeyframe>`, `on_change`).
- `OnionSkinRangeBar`, `IkChainPreview`, `SpringPhysicsPlayground`, `ParticleEmitterCard`, `SafeFrameViewportCard`.
- `TileGridEditor` (`model: TileGridModel`) & `NineSliceEditor` (`value: NineSliceInsets`).
- `ToolDock`, `HierarchyTree`, `LayerStackPanel`, `AssetTileGrid`, and `GridSlicePreview`.

## Multi-Track Timeline & Audio (`studio`)

- `StudioTimeline`: Multi-track clip and keyframe editor (`duration: f64`, `playhead: f64`, `tracks: Vec<TimelineTrack>`, `snap_fps: Option<u32>`, `work_area: Option<(f64, f64)>`, `zoom_level: f64`, `on_scrub`, `on_trim_segment`, `on_move_segments`, `on_change_keyframes`).
- `AudioWaveformScrubber`: Mirrored peak scrubber with loop handles (`peaks: Vec<f32>`, `duration_secs: f64`, `current_time: f64`, `loop_range: (f64, f64)`, `on_scrub`, `on_change_loop`).
- `TransportControlBar` (SMPTE timecode), `ParametricEqGraph` (`bands: Vec<EqBand>`), `SpectrumBars`, `TimelineMarkerBar`, and `SubtitleCueEditor`.
