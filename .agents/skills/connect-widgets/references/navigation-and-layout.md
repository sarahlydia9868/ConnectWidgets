# Navigation, Surfaces & Layout (`navigation`, `layout`)

## App Shell & Navigation (`navigation`)

- `NavigationView`: Responsive desktop rail + mobile drawer shell:
  ```rust
  NavigationView {
      brand_title: "ConnectWidgets".to_string(),
      brand_icon: None, // Optional Element for custom logo/icon
      groups: vec![NavGroup::new("main", vec![
          NavItem::new("home", "Home").with_icon(IconName::Home),
      ])],
      footer_items: vec![NavItem::new("settings", "Settings").with_icon(IconName::Sliders)],
      active_item_id: active_id(),
      on_select_item: move |id| active_id.set(id),
      top_bar_slot: Some(rsx! { /* header content & window controls */ }),
      on_header_mousedown: None,   // Optional frameless window drag handler
      on_header_doubleclick: None, // Optional frameless maximize toggle
      PageContent {}
  }
  ```
- `AppMenuBar`: Desktop top menu bar (`menus: Vec<MenuBarRootItem>`, `right_status: Option<String>`, `on_action: EventHandler<String>`).
- `FloatingDock`: Proximity-magnifying single-select dock (`items: Vec<DockAppItem>`, `active_id: String`, `on_select: EventHandler<String>`, `vertical: bool`, `edge: Option<DockEdge>`, `fixed_bottom: bool`; supports `DockDivider` / `.with_divider_before()` and `.with_shortcut(...)`).
- `ToggleDock`: Proximity-magnifying multi-select tool dock (`items: Vec<DockAppItem>`, `selected_ids: Vec<String>`, `on_toggle`, `on_change`, `vertical: bool`, `edge: Option<DockEdge>`, `fixed_bottom: bool`, plus `toggle_dock_selection`).
- `StudioStatusBar`: Bottom status bar (`items: Vec<StatusBarSegment>`, `on_click_item: Option<EventHandler<String>>`).
- `AnnouncementBar`: Dismissible top banner (`is_open: bool`, `badge: Option<String>`, `message: String`, `cta_label`, `on_cta`, `on_dismiss`).
- `SegmentedControl` / `PivotTabs`: `options` or `tabs: Vec<TabOption>`, `value` / `active_tab: String`, `on_change: EventHandler<String>`.
- `TabView`: Closable/addable document tabs (`tabs: Vec<CloseableTab>`, `active_id: String`, `on_select`, `on_close_tab`, `on_add_tab`).
- `Stepper`: Multi-step progress header (`steps: Vec<StepItem>`, `active_step: usize`, `on_step_click`).
- `BreadcrumbBar`: Path trail (`items: Vec<BreadcrumbItem>`, `on_navigate: EventHandler<String>`).
- `CommandBar`: Primary action bar (`primary_actions: Vec<CommandBarAction>`, `on_action: EventHandler<String>`).
- `Pagination`: Page selector (`current_page: usize`, `total_pages: usize`, `on_page_change: EventHandler<usize>`).

## Surfaces, Animated Backdrop, Split Panes & Grids (`layout`)

- `AnimatedBackdrop`: GPU CSS + HiDPI Canvas2D background stage (`settings: Option<BackdropSettings>` — omit to track `use_connect_theme().backdrop`, `fullscreen: bool`, `class: String`, `style: String`). Automatically mounted inside `NavigationView` and also usable inside standalone containers (`position: relative; overflow: hidden;`).
- `Panel`: Primary container surface (`padded: bool`, `class: Option<String>`, `children`).
- `Card`: Interactive card with optional pointer spotlight (`interactive: bool`, `onclick`, `children`).
- `SectionHeader`: Clean section title (`title: String`, `subtitle: Option<String>`, `trailing: Option<Element>`).
- `Divider`: Horizontal or vertical rule (`label: Option<String>`, `vertical: bool`).
- `Expander` / `Accordion`: Collapsible disclosure sections (`AccordionItem::new(id, title, body)`).
- `SplitView`: Collapsible side pane + main content (`pane_open: bool`, `pane_width_px: u32`, `pane: Element`, `children`).
- `ResizableSplitPane`: Draggable ratio splitter (`ratio: f64`, `min_ratio: f64`, `max_ratio: f64`, `on_ratio_change`, `first: Element`, `second: Element`).
- `DockableWorkspace`: Multi-panel dock/float workspace (`panels: Vec<DockPanelItem>`, `on_change: Option<EventHandler<Vec<DockPanelItem>>>`).
- `BentoGrid` & `BentoTile`: Responsive multi-column dashboard tiles (`cols: u8`, `col_span: u8`, `row_span: u8`, `eyebrow`, `title`).
- `Carousel`: Slide deck (`slides: Vec<CarouselSlide>`, `active_index: usize`, `on_change`).
- `AspectRatioBox` (`ratio: f64`) & `ResponsiveViewportFrame` (interactive viewport width simulator).
