# Windows, Shells & Overlays (`windows`, `overlays`)

## Desktop & Floating Windows (`windows`)

### `ResizableWindow`
8-direction resizable window with title-bar drag, edge snap zones, shade collapse, peek toggle, minimize, maximize, and close:

```rust
ResizableWindow {
    title: "Inspector".to_string(),
    icon: Some(IconName::Sparkles),
    initial_pos: (120.0, 96.0),
    initial_size: (500.0, 360.0),
    min_size: (300.0, 200.0),
    inline_preview: false, // Set true only when embedding statically inside a layout card
    enable_edge_snap: true,
    on_minimize: Some(EventHandler::new(move |_| minimized.set(true))),
    on_close: Some(EventHandler::new(move |_| open.set(false))),
    WindowBody {}
}
```

### Companion Window Controls
- `FloatingWindow`: Compact draggable utility window (`title`, `initial_pos`, `width_px`, `collapsible`, `on_close`, `children`).
- `MinimizedWindowShelf`: Bottom task pill bar (`items: Vec<ShelfWindowItem>`, `on_restore: EventHandler<String>`, `on_close_item: Option<EventHandler<String>>`).
- `PipMiniPlayer`: 4-corner magnetic picture-in-picture overlay (`title`, `default_corner: PipCorner`, `playing`, `progress_pct`, `on_toggle_play`, `on_close`).
- `DrawerShell`: Slide-over edge drawer (`is_open: bool`, `side: DrawerSide::{Left, Right, Bottom}`, `title`, `tabs: Vec<DrawerTab>`, `active_tab`, `on_close`).

## Dialogs, Menus & Flyouts (`overlays`)

> `ModalDialog`, `ContentDialog`, and `DrawerShell` automatically attach `use_dialog_focus_trap` (`Tab` / `Shift+Tab` cycle inside the open dialog and restore focus to the trigger element on close). `ModalDialog`, `ContentDialog`, `DrawerShell`, `CommandPalette`, `ShortcutSheetModal`, and `AnchoredFlyout` (`Popover`, `MenuFlyout`, `Select`, `ComboBox`) use `use_presence(is_open, exit_ms)` for smooth exit transitions before unmounting. `MenuFlyout`, `ContextMenuArea`, and `AppMenuBar` support `ArrowUp`, `ArrowDown`, `Home`, `End`, `Enter`, and `Escape` keyboard navigation.

- `ContentDialog` / `ModalDialog`:
  ```rust
  ContentDialog {
      is_open: open(),
      title: "Confirm Action".to_string(),
      primary_button_text: Some("Confirm".to_string()),
      secondary_button_text: Some("Cancel".to_string()),
      on_primary_click: Some(EventHandler::new(move |_| open.set(false))),
      on_close: move |_| open.set(false),
      on_dismiss: Some(EventHandler::new(move |_| open.set(false))),
      "Body content"
  }
  ```
- `CommandPalette`: Spotlight launcher (`is_open: bool`, `items: Vec<CommandPaletteItem>`, `on_select: EventHandler<String>`, `on_close`).
- `ContextMenuArea`: Right-click region (`items: Vec<FlyoutMenuItem>`, `on_select: EventHandler<String>`, `children`).
- `RadialPieMenu` & `RadialPieMenuArea`: Annular SVG cursor menu (`slices: Vec<PieSliceItem>`, `on_select: EventHandler<String>`).
- `AnchoredFlyout`: Viewport-clamped floating container (`is_open`, `anchor_rect`, `on_close`, `children`).
- `Popover` / `MenuFlyout`: Trigger button + anchored overlay (`label: String`, `items` for `MenuFlyout`).
- `Tooltip`: Hover/focus label (`text: String`, `children`).
- `TeachingTip`: Dismissible callout card (`is_open`, `title`, `subtitle`, `action_label`, `on_action`, `on_close`).
- `ShortcutSheetModal`: Grouped shortcut reference modal (`is_open`, `groups: Vec<ShortcutGroup>`, `on_close`).
- `TourSpotlightCard`: Multi-step walkthrough (`is_open`, `steps: Vec<TourStep>`, `active_step: usize`, `on_step_change`, `on_finish`).
