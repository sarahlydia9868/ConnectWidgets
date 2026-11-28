use connect_widgets::{
    BadgeSeverity, CodeBlock, GlassCard, GlassPanel, Icon, IconName, InfoBadge, TagChip,
    CONNECT_WIDGETS_VERSION,
};
use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GalleryPageId {
    Home,
    Windows,
    BasicInput,
    TextFields,
    DateTime,
    Navigation,
    Layout,
    Collections,
    DialogsFlyouts,
    StatusInfo,
    CanvasMotion,
    Theming,
}

impl GalleryPageId {
    pub const fn as_id(self) -> &'static str {
        match self {
            Self::Home => "home",
            Self::Windows => "windows",
            Self::BasicInput => "basic-input",
            Self::TextFields => "text-fields",
            Self::DateTime => "date-time",
            Self::Navigation => "navigation",
            Self::Layout => "layout",
            Self::Collections => "collections",
            Self::DialogsFlyouts => "dialogs-flyouts",
            Self::StatusInfo => "status-info",
            Self::CanvasMotion => "canvas-motion",
            Self::Theming => "theming",
        }
    }

    pub fn from_id(id: &str) -> Self {
        match id {
            "windows" => Self::Windows,
            "basic-input" => Self::BasicInput,
            "text-fields" => Self::TextFields,
            "date-time" => Self::DateTime,
            "navigation" => Self::Navigation,
            "layout" => Self::Layout,
            "collections" => Self::Collections,
            "dialogs-flyouts" => Self::DialogsFlyouts,
            "status-info" => Self::StatusInfo,
            "canvas-motion" => Self::CanvasMotion,
            "theming" => Self::Theming,
            _ => Self::Home,
        }
    }
}

pub struct CategoryMeta {
    pub id: GalleryPageId,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub icon: IconName,
    pub controls: &'static [&'static str],
}

pub const GALLERY_CATEGORIES: [CategoryMeta; 11] = [
    CategoryMeta {
        id: GalleryPageId::Windows,
        title: "Windows & Shells",
        subtitle: "8-way resizable translucent windows with Ghost Eye peek-through, Edge Aero-Snap, MinimizedWindowShelf, corner-snapping PipMiniPlayer, and drawers.",
        icon: IconName::AppWindow,
        controls: &[
            "ResizableWindow", "FloatingWindow", "PipMiniPlayer",
            "MinimizedWindowShelf", "DrawerShell", "WindowSnapZone", "WindowRect",
        ],
    },
    CategoryMeta {
        id: GalleryPageId::BasicInput,
        title: "Basic Input",
        subtitle: "Buttons, MorphingButton, HotkeyRecorder, rotary knobs, 2D XY pads, LevelsHistogram, ColorHarmonyStrip, HSV studio, and gradients.",
        icon: IconName::MousePointer,
        controls: &[
            "Button", "MorphingButton", "IconButton", "ToggleButton", "SplitButton",
            "DropDownButton", "HyperlinkButton", "HotkeyRecorder", "ToggleSwitch", "Checkbox",
            "RadioGroup", "ComboBox", "Select", "Slider", "RangeSlider", "RotaryKnob",
            "XyVectorPad", "LevelsHistogram", "ColorHarmonyStrip", "RatingControl",
            "ColorSwatchPicker", "ColorSwatchPopover", "HsvColorPicker", "GradientBarEditor", "AngleDial",
        ],
    },
    CategoryMeta {
        id: GalleryPageId::TextFields,
        title: "Text & Fields",
        subtitle: "Text inputs, SyntaxCodeEditor, CommandTerminal REPL, EnvVarEditor, LCS DiffViewer, live MarkdownPreview, TagInput, and PinInput.",
        icon: IconName::Type,
        controls: &[
            "TextBox", "PasswordBox", "SearchBox", "AutoSuggestBox",
            "SyntaxCodeEditor", "CommandTerminal", "EnvVarEditor", "DiffViewer",
            "MarkdownPreview", "TagInput", "PinInput", "NumberBox", "TextArea", "Kbd", "CodeBlock",
        ],
    },
    CategoryMeta {
        id: GalleryPageId::DateTime,
        title: "Date & Time",
        subtitle: "Inline calendars, DateRangePicker, ActivityHeatmap, PomodoroTimerCard, CronScheduleBuilder, TimezoneWorldClockStrip, and pickers.",
        icon: IconName::Calendar,
        controls: &[
            "CalendarView", "DateRangePicker", "ActivityHeatmap", "PomodoroTimerCard",
            "CronScheduleBuilder", "TimezoneWorldClockStrip", "DatePicker",
            "TimePicker", "FloatingDateTimePicker",
        ],
    },
    CategoryMeta {
        id: GalleryPageId::Navigation,
        title: "Navigation",
        subtitle: "Collapsible navigation rails, AppMenuBar, AnnouncementBar, StudioStatusBar, sliding pills, tabs, steppers, and pagination.",
        icon: IconName::Compass,
        controls: &[
            "NavigationView", "AppMenuBar", "AnnouncementBar", "StudioStatusBar",
            "SegmentedControl", "PivotTabs", "TabView", "Stepper", "BreadcrumbBar",
            "CommandBar", "Pagination",
        ],
    },
    CategoryMeta {
        id: GalleryPageId::Layout,
        title: "Layout & Surfaces",
        subtitle: "Refractive panels, spotlight GlassCard, ResponsiveViewportFrame, AspectRatioBox, Carousel, BentoGrid, DockableWorkspace, and split panes.",
        icon: IconName::Layers,
        controls: &[
            "GlassPanel", "GlassCard", "ResponsiveViewportFrame", "AspectRatioBox",
            "Carousel", "BentoGrid", "BentoTile", "DockableWorkspace",
            "SectionHeader", "Divider", "Expander", "Accordion", "SplitView", "ResizableSplitPane",
        ],
    },
    CategoryMeta {
        id: GalleryPageId::Collections,
        title: "Collections & Data",
        subtitle: "DataTables, PropertyGridEditor, FilterPillBar, MasterDetailView, JsonTreeInspector, TransferList, KanbanBoard, and 10k-row VirtualLog.",
        icon: IconName::FolderTree,
        controls: &[
            "DataTable", "PropertyGridEditor", "FilterPillBar", "MasterDetailView",
            "JsonTreeInspector", "TransferList", "KanbanBoard", "LogConsoleViewer",
            "VirtualScrollList", "PropertyList", "TreeView", "ListView", "TagChip",
        ],
    },
    CategoryMeta {
        id: GalleryPageId::DialogsFlyouts,
        title: "Dialogs & Flyouts",
        subtitle: "Modal dialogs, CommandPalette, UndoHistoryPanel, MacroActionStrip, ShortcutSheetModal, TourSpotlightCard, RadialPieMenu, and flyouts.",
        icon: IconName::MessageSquare,
        controls: &[
            "ContentDialog", "ModalDialog", "CommandPalette", "UndoHistoryPanel",
            "MacroActionStrip", "ShortcutSheetModal", "TourSpotlightCard", "RadialPieMenu",
            "RadialPieMenuArea", "ContextMenuArea", "Popover", "MenuFlyout", "Tooltip", "TeachingTip",
        ],
    },
    CategoryMeta {
        id: GalleryPageId::StatusInfo,
        title: "Status, Info & Media",
        subtitle: "StudioTimeline, TimelineMarkerBar, SubtitleCueEditor, RadarSpiderChart, SparkBarList, StorageMeter, EQ, Spectrum, and Toast Deck.",
        icon: IconName::Bell,
        controls: &[
            "StudioTimeline", "TransportControlBar", "TimelineMarkerBar", "SubtitleCueEditor",
            "ParametricEqGraph", "SpectrumBars", "AudioWaveformScrubber", "RadarSpiderChart",
            "SparkBarList", "StorageMeter", "BeforeAfterSlider", "GaugeMeter", "LineAreaChart",
            "BarChart", "DonutChart", "NotificationCenterPopover", "StatCard", "Sparkline",
            "Timeline", "InfoBar", "InfoBadge", "ProgressBar", "ProgressRing",
            "ToastProvider", "Avatar", "AvatarGroup", "Skeleton", "EmptyState", "FileDropzone",
        ],
    },
    CategoryMeta {
        id: GalleryPageId::CanvasMotion,
        title: "Canvas, Motion & Inspectors",
        subtitle: "2D stage, SpringPhysicsPlayground, ParticleEmitterCard, SafeFrameOverlay, IkChainPreview, KeyframeCurveEditor, TileGrid, and NodeGraph.",
        icon: IconName::Sparkles,
        controls: &[
            "InteractiveCanvas", "ContextualFloatingBar", "SpringPhysicsPlayground",
            "ParticleEmitterCard", "SafeFrameOverlay", "SafeFrameViewportCard",
            "KeyframeCurveEditor", "IkChainPreview", "TileGridEditor", "NineSliceEditor",
            "LayerStackPanel", "NodeGraphEditor", "CanvasMinimap", "CanvasRuler",
            "MotionPathOverlay", "OnionSkinRangeBar", "TransformInspector", "ScrubNumberInput",
            "CubicBezierEditor", "HierarchyTree", "ToolDock", "AssetTileGrid", "GridSlicePreview",
        ],
    },
    CategoryMeta {
        id: GalleryPageId::Theming,
        title: "Theming & Tokens",
        subtitle: "Live Liquid Glass customizer, Windows & Android system accent + auto dark/light sync, contrast guard, and scoped CSS custom properties.",
        icon: IconName::Palette,
        controls: &[
            "ConnectThemeProvider",
            "GlassCustomizerPanel",
            "GlassCustomizerPopover",
            "ThemePreference",
            "use_connect_theme",
            "detect_system_accent_hex",
            "detect_system_theme_mode",
            "compute_accent_palette",
        ],
    },
];

#[component]
pub fn HomeOverviewPage(on_navigate: EventHandler<GalleryPageId>) -> Element {
    rsx! {
        div {
            class: "cw-stack-lg cw-w-full cw-anim-fade",
            GlassPanel {
                style: "border-radius:26px;padding:30px 32px;position:relative;overflow:hidden;".to_string(),
                div {
                    aria_hidden: "true",
                    style: "pointer-events:none;position:absolute;top:-90px;right:-70px;width:360px;height:360px;\
                            border-radius:999px;filter:blur(64px);opacity:0.28;background:var(--cw-accent-primary);",
                }
                div {
                    class: "cw-hero-grid",
                    div {
                        class: "cw-stack-sm",
                        div {
                            class: "cw-row-wrap",
                            TagChip { label: format!("ConnectWidgets v{CONNECT_WIDGETS_VERSION}"), selected: true }
                            TagChip { label: "100% Rust + Dioxus".to_string() }
                            TagChip { label: "Desktop · Web · Android · iOS".to_string() }
                        }
                        h1 {
                            class: "cw-text-fg",
                            style: "font-size:32px;font-weight:800;letter-spacing:-0.025em;margin:4px 0 0;",
                            "Reusable UI Component Gallery"
                        }
                        p {
                            class: "cw-text-sm cw-text-muted",
                            style: "max-width:680px;",
                            "Explore 140+ general-purpose and creative-studio cross-platform Dioxus controls crafted with translucent Liquid Glass surfaces, OS accent sync, self-contained zero-Node CSS, and 8-way resizable windowing."
                        }
                    }

                    div {
                        CodeBlock {
                            language: "rust".to_string(),
                            code: "use connect_widgets::*;\n\nrsx! {\n    ConnectThemeProvider {\n        ResizableWindow {\n            is_open: true,\n            title: \"Inspector\",\n            on_close: move |_| {},\n            Button { variant: ButtonVariant::Accent, \"Run\" }\n        }\n    }\n}".to_string(),
                        }
                    }
                }
            }

            div {
                class: "cw-stack-md",
                h2 {
                    class: "cw-text-fg",
                    style: "font-size:18px;font-weight:800;margin:0;",
                    "All Control Categories"
                }
                div {
                    class: "cw-category-grid",
                    for cat in GALLERY_CATEGORIES.iter() {
                        {
                            let target = cat.id;
                            let visible_controls: Vec<&str> = cat.controls.iter().take(4).copied().collect();
                            let extra = cat.controls.len().saturating_sub(4);
                            rsx! {
                                GlassCard {
                                    key: "{cat.id.as_id()}",
                                    interactive: true,
                                    style: "border-radius:24px;padding:20px;display:flex;flex-direction:column;justify-content:space-between;gap:16px;".to_string(),
                                    onclick: move |_| on_navigate.call(target),
                                    div {
                                        class: "cw-stack-sm",
                                        div {
                                            class: "cw-row-between",
                                            div {
                                                style: "width:40px;height:40px;border-radius:14px;background:rgba(var(--cw-accent-rgb),0.18);\
                                                        border:1px solid rgba(var(--cw-accent-border-rgb),0.4);display:flex;align-items:center;justify-content:center;",
                                                Icon { name: cat.icon, size: 19, class: "cw-text-accent".to_string() }
                                            }
                                            InfoBadge { value: cat.controls.len().to_string(), severity: BadgeSeverity::Neutral }
                                        }
                                        div {
                                            h3 {
                                                class: "cw-text-base cw-text-fg",
                                                style: "font-weight:700;margin:0;",
                                                "{cat.title}"
                                            }
                                            p {
                                                class: "cw-text-xs cw-text-muted",
                                                style: "margin-top:4px;",
                                                "{cat.subtitle}"
                                            }
                                        }
                                    }

                                    div {
                                        class: "cw-row-wrap",
                                        style: "gap:6px;",
                                        for c in visible_controls {
                                            span {
                                                key: "{c}",
                                                class: "cw-mono cw-text-muted",
                                                style: "padding:2px 8px;border-radius:8px;font-size:11px;background:var(--cw-bg-subtle);border:1px solid var(--cw-border);",
                                                "{c}"
                                            }
                                        }
                                        if extra > 0 {
                                            span {
                                                class: "cw-mono cw-text-subtle",
                                                style: "padding:2px 8px;border-radius:8px;font-size:11px;background:var(--cw-bg-subtle);",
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
}
