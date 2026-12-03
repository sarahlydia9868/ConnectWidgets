use connect_widgets::{Card, CodeBlock, Icon, IconName, Panel, CONNECT_WIDGETS_VERSION};
use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GalleryPageId {
    Home,
    Inputs,
    Windows,
    Overlays,
    Navigation,
    Layout,
    Data,
    Feedback,
    Studio,
    Appearance,
}

impl GalleryPageId {
    pub const fn as_id(self) -> &'static str {
        match self {
            Self::Home => "home",
            Self::Inputs => "inputs",
            Self::Windows => "windows",
            Self::Overlays => "overlays",
            Self::Navigation => "navigation",
            Self::Layout => "layout",
            Self::Data => "data",
            Self::Feedback => "feedback",
            Self::Studio => "studio",
            Self::Appearance => "appearance",
        }
    }

    pub fn from_id(id: &str) -> Self {
        match id {
            "inputs" => Self::Inputs,
            "windows" => Self::Windows,
            "overlays" => Self::Overlays,
            "navigation" => Self::Navigation,
            "layout" => Self::Layout,
            "data" => Self::Data,
            "feedback" => Self::Feedback,
            "studio" => Self::Studio,
            "appearance" => Self::Appearance,
            _ => Self::Home,
        }
    }
}

pub struct CategoryMeta {
    pub id: GalleryPageId,
    pub title: &'static str,
    pub icon: IconName,
    pub controls: &'static [&'static str],
}

pub const GALLERY_CATEGORIES: [CategoryMeta; 9] = [
    CategoryMeta {
        id: GalleryPageId::Inputs,
        title: "Inputs & Pickers",
        icon: IconName::MousePointer,
        controls: &[
            "Button", "MorphingButton", "IconButton", "ToggleButton", "SplitButton",
            "DropDownButton", "HyperlinkButton", "Checkbox", "ToggleSwitch", "RadioGroup",
            "ComboBox", "Select", "Slider", "RangeSlider", "RatingControl",
            "TextBox", "PasswordBox", "SearchBox", "AutoSuggestBox", "NumberBox",
            "TextArea", "TagInput", "PinInput", "DatePicker", "TimePicker",
            "FloatingDateTimePicker", "CalendarView", "DateRangePicker", "ActivityHeatmap",
            "ColorSwatchPicker", "ColorSwatchPopover", "HsvColorPicker", "GradientBarEditor",
            "AngleDial", "ColorHarmonyStrip", "LevelsHistogram", "RotaryKnob",
            "XyVectorPad", "HotkeyRecorder", "Form", "FormField",
        ],
    },
    CategoryMeta {
        id: GalleryPageId::Windows,
        title: "Windows & Workspace",
        icon: IconName::AppWindow,
        controls: &[
            "ResizableWindow", "FloatingWindow", "PipMiniPlayer",
            "MinimizedWindowShelf", "DrawerShell", "DockableWorkspace",
            "WindowSnapZone", "WindowRect",
        ],
    },
    CategoryMeta {
        id: GalleryPageId::Overlays,
        title: "Overlays & Menus",
        icon: IconName::MessageSquare,
        controls: &[
            "ModalDialog", "ContentDialog", "CommandPalette", "ContextMenuArea",
            "RadialPieMenu", "RadialPieMenuArea", "Popover", "MenuFlyout",
            "Tooltip", "TeachingTip", "ShortcutSheetModal", "TourSpotlightCard",
        ],
    },
    CategoryMeta {
        id: GalleryPageId::Navigation,
        title: "Navigation",
        icon: IconName::Compass,
        controls: &[
            "NavigationView", "FloatingDock", "ToggleDock", "AppMenuBar",
            "StudioStatusBar", "AnnouncementBar", "SegmentedControl", "PivotTabs",
            "TabView", "Stepper", "BreadcrumbBar", "CommandBar", "Pagination",
        ],
    },
    CategoryMeta {
        id: GalleryPageId::Layout,
        title: "Layout & Surfaces",
        icon: IconName::Layers,
        controls: &[
            "AnimatedBackdrop", "Panel", "Card", "SectionHeader", "Divider", "Expander",
            "Accordion", "SplitView", "ResizableSplitPane", "Carousel", "BentoGrid",
            "BentoTile", "ResponsiveViewportFrame", "AspectRatioBox",
        ],
    },
    CategoryMeta {
        id: GalleryPageId::Data,
        title: "Data & Charts",
        icon: IconName::FolderTree,
        controls: &[
            "TreeView", "ListView", "MediaPreviewer", "HexViewer", "LargeJsonOutlineView",
            "ImageViewer", "TextDataViewer", "VideoPlayer", "AudioPlayer", "DataTable",
            "PropertyGridEditor", "PropertyList", "FilterPillBar", "MasterDetailView",
            "JsonTreeInspector", "TransferList", "KanbanBoard", "VirtualScrollList",
            "LogConsoleViewer", "TagChip", "LineAreaChart", "BarChart", "DonutChart",
            "RadarSpiderChart", "SparkBarList", "GaugeMeter", "StorageMeter", "StatCard",
            "Sparkline", "Timeline",
        ],
    },
    CategoryMeta {
        id: GalleryPageId::Feedback,
        title: "Feedback & Status",
        icon: IconName::Bell,
        controls: &[
            "ToastProvider", "NotificationCenterPopover", "InfoBar", "InfoBadge",
            "ProgressBar", "ProgressRing", "Avatar", "AvatarGroup",
            "Skeleton", "EmptyState", "FileDropzone", "BeforeAfterSlider",
        ],
    },
    CategoryMeta {
        id: GalleryPageId::Studio,
        title: "Code & Studio",
        icon: IconName::Code,
        controls: &[
            "SyntaxCodeEditor", "CommandTerminal", "EnvVarEditor", "DiffViewer",
            "MarkdownPreview", "CodeBlock", "Kbd", "UndoHistoryPanel", "MacroActionStrip",
            "InteractiveCanvas", "ContextualFloatingBar", "TransformInspector",
            "ScrubNumberInput", "CubicBezierEditor", "HierarchyTree", "ToolDock",
            "LayerStackPanel", "AssetTileGrid", "GridSlicePreview", "NodeGraphEditor",
            "KeyframeCurveEditor", "IkChainPreview", "SpringPhysicsPlayground",
            "ParticleEmitterCard", "SafeFrameOverlay", "SafeFrameViewportCard",
            "TileGridEditor", "NineSliceEditor", "CanvasMinimap", "CanvasRuler",
            "MotionPathOverlay", "OnionSkinRangeBar", "StudioTimeline",
            "TransportControlBar", "TimelineMarkerBar", "SubtitleCueEditor",
            "ParametricEqGraph", "SpectrumBars", "AudioWaveformScrubber",
        ],
    },
    CategoryMeta {
        id: GalleryPageId::Appearance,
        title: "Appearance",
        icon: IconName::Palette,
        controls: &[
            "ConnectThemeProvider", "AppearancePanel", "AppearancePopover",
            "BackdropPanel", "BackdropSettings", "BackdropStyle", "MouseEffect",
            "SurfaceSettings", "ThemePreference", "use_connect_theme",
            "detect_system_accent_hex", "compute_accent_palette",
        ],
    },
];

#[component]
pub fn HomeOverviewPage(on_navigate: EventHandler<GalleryPageId>) -> Element {
    rsx! {
        div {
            class: "cw-stack-lg cw-w-full",
            Panel {
                style: "border-radius:var(--cw-radius-lg, 16px);padding:22px 24px;".to_string(),
                div {
                    class: "cw-hero-grid",
                    div {
                        class: "cw-stack-xs",
                        h1 {
                            class: "cw-text-fg",
                            style: "font-size:26px;font-weight:800;letter-spacing:-0.025em;margin:0;",
                            "ConnectWidgets"
                        }
                        p {
                            class: "cw-text-xs cw-text-muted cw-tabular",
                            "v{CONNECT_WIDGETS_VERSION} · Dioxus 0.6 · Desktop, Web, Mobile"
                        }
                    }

                    div {
                        CodeBlock {
                            language: "rust".to_string(),
                            code: "use connect_widgets::*;\n\nrsx! {\n    ConnectThemeProvider {\n        Button { variant: ButtonVariant::Accent, \"Run\" }\n    }\n}".to_string(),
                        }
                    }
                }
            }

            div {
                class: "cw-category-grid",
                for cat in GALLERY_CATEGORIES.iter() {
                    {
                        let target = cat.id;
                        let visible_controls = cat.controls.iter().take(4).copied().collect::<Vec<_>>().join(", ");
                        let extra = cat.controls.len().saturating_sub(4);
                        let summary = if extra > 0 {
                            format!("{visible_controls} +{extra}")
                        } else {
                            visible_controls
                        };
                        rsx! {
                            Card {
                                key: "{cat.id.as_id()}",
                                interactive: true,
                                style: "border-radius:var(--cw-radius-lg, 16px);padding:16px 18px;display:flex;flex-direction:column;justify-content:space-between;gap:10px;".to_string(),
                                onclick: move |_| on_navigate.call(target),
                                div {
                                    class: "cw-row-between",
                                    div {
                                        class: "cw-row",
                                        style: "gap:8px;",
                                        Icon { name: cat.icon, size: 16, class: "cw-text-accent".to_string() }
                                        h3 {
                                            class: "cw-text-base cw-text-fg",
                                            style: "font-weight:700;margin:0;",
                                            "{cat.title}"
                                        }
                                    }
                                    span {
                                        class: "cw-text-xs cw-text-muted cw-tabular",
                                        style: "font-weight:600;",
                                        "{cat.controls.len()}"
                                    }
                                }

                                p {
                                    class: "cw-mono cw-text-xs cw-text-muted",
                                    style: "margin:0;line-height:1.5;",
                                    "{summary}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
