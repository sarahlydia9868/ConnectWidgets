use connect_widgets::{
    BadgeSeverity, Card, CodeBlock, Icon, IconName, InfoBadge, Panel, TagChip,
    CONNECT_WIDGETS_VERSION,
};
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
        icon: IconName::Sparkles,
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
                style: "border-radius:24px;padding:24px 28px;position:relative;overflow:hidden;".to_string(),
                div {
                    aria_hidden: "true",
                    style: "pointer-events:none;position:absolute;top:-110px;right:-90px;width:420px;height:420px;\
                            border-radius:999px;background:radial-gradient(circle, rgba(var(--cw-accent-rgb), 0.26) 0%, rgba(var(--cw-accent-rgb), 0.09) 42%, transparent 74%);",
                }
                div {
                    class: "cw-hero-grid",
                    div {
                        class: "cw-stack-sm",
                        div {
                            class: "cw-row-wrap",
                            TagChip { label: format!("v{CONNECT_WIDGETS_VERSION}"), selected: true }
                            TagChip { label: "Dioxus 0.6".to_string() }
                            TagChip { label: "Desktop · Web · Mobile".to_string() }
                        }
                        h1 {
                            class: "cw-text-fg",
                            style: "font-size:28px;font-weight:800;letter-spacing:-0.025em;margin:2px 0 0;",
                            "ConnectWidgets"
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
                        let visible_controls: Vec<&str> = cat.controls.iter().take(4).copied().collect();
                        let extra = cat.controls.len().saturating_sub(4);
                        rsx! {
                            Card {
                                key: "{cat.id.as_id()}",
                                interactive: true,
                                style: "border-radius:22px;padding:18px;display:flex;flex-direction:column;justify-content:space-between;gap:14px;".to_string(),
                                onclick: move |_| on_navigate.call(target),
                                div {
                                    class: "cw-row-between",
                                    div {
                                        class: "cw-row",
                                        style: "gap:10px;",
                                        div {
                                            style: "width:36px;height:36px;border-radius:12px;background:rgba(var(--cw-accent-rgb),0.16);\
                                                    border:1px solid rgba(var(--cw-accent-border-rgb),0.36);display:flex;align-items:center;justify-content:center;flex-shrink:0;",
                                            Icon { name: cat.icon, size: 17, class: "cw-text-accent".to_string() }
                                        }
                                        h3 {
                                            class: "cw-text-base cw-text-fg",
                                            style: "font-weight:700;margin:0;",
                                            "{cat.title}"
                                        }
                                    }
                                    InfoBadge { value: cat.controls.len().to_string(), severity: BadgeSeverity::Neutral }
                                }

                                div {
                                    class: "cw-row-wrap",
                                    style: "gap:5px;",
                                    for c in visible_controls {
                                        span {
                                            key: "{c}",
                                            class: "cw-mono cw-text-muted",
                                            style: "padding:2px 7px;border-radius:7px;font-size:11px;background:var(--cw-bg-subtle);border:1px solid var(--cw-border);",
                                            "{c}"
                                        }
                                    }
                                    if extra > 0 {
                                        span {
                                            class: "cw-mono cw-text-subtle",
                                            style: "padding:2px 7px;border-radius:7px;font-size:11px;background:var(--cw-bg-subtle);",
                                            "+{extra}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
