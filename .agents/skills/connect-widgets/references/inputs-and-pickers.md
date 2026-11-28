# Inputs, Pickers & Parameter Controls (`inputs`, `datetime`)

## Buttons & Actions

- `Button`: `variant` (`ButtonVariant::{Accent, Standard, Subtle, Outline, Danger}`), `size` (`ControlSize::{Sm, Md, Lg}`), `loading: bool`, `disabled: bool`, `submit: bool` (`type="submit"` inside `Form`), `left_icon: Option<IconName>`, `onclick`.
- `IconButton`: `icon: IconName`, `label: String` (accessible `aria-label`), `variant`, `size`, `onclick`.
- `MorphingButton`: `state: MorphButtonState` (`Idle`, `Loading`, `Success`, `Error`), `idle_label`, `loading_label`, `success_label`, `error_label`, `idle_icon`, `onclick`.
- `ToggleButton`: `pressed: bool`, `on_toggle: EventHandler<bool>`, `left_icon`.
- `SplitButton` / `DropDownButton`: `label: String`, `items: Vec<MenuActionItem>`, `on_primary_click` (`SplitButton`), `on_select_item: EventHandler<String>`.
- `HyperlinkButton`: `href: Option<String>`, `onclick`.

## Selection, Sliders & Ratings

- `Checkbox`: `checked: bool`, `indeterminate: bool`, `label: Option<String>`, `on_change: EventHandler<bool>`.
- `ToggleSwitch` / `ToggleSwitchRow`: `checked: bool`, `on_toggle: EventHandler<bool>`, `small: bool`, `on_label`, `off_label`.
- `RadioGroup`: `options: Vec<RadioOption>`, `value: String`, `on_change: EventHandler<String>`.
- `ComboBox` / `Select`: `options: Vec<SelectOption>`, `value: String`, `searchable: bool` (`ComboBox`), `on_change: EventHandler<String>`.
- `Slider`: `value: f64`, `min: f64`, `max: f64`, `step: f64`, `label`, `value_label`, `on_change: EventHandler<f64>`.
- `RangeSlider`: `value: (f64, f64)`, `min: f64`, `max: f64`, `on_change: EventHandler<(f64, f64)>`.
- `RatingControl`: `value: u8`, `max: u8`, `on_change: EventHandler<u8>`.

## Text, Numeric, Tag & PIN Fields

- `TextBox` / `PasswordBox` / `SearchBox`: `value: String`, `label: Option<String>`, `placeholder: String`, `clearable: bool`, `left_icon: Option<IconName>`, `error_text: Option<String>`, `on_change: EventHandler<String>`.
- `AutoSuggestBox`: `value: String`, `suggestions: Vec<SuggestionItem>`, `on_change: EventHandler<String>`, `on_select: Option<EventHandler<SuggestionItem>>`.
- `NumberBox`: `value: f64`, `min: f64`, `max: f64`, `step: f64`, `on_change: EventHandler<f64>`.
- `TextArea`: `value: String`, `rows: u32`, `max_length: Option<usize>`, `show_count: bool`, `on_change: EventHandler<String>`.
- `TagInput`: `tags: Vec<String>`, `max_tags: Option<usize>`, `on_change: EventHandler<Vec<String>>`.
- `PinInput`: `value: String`, `length: usize`, `masked: bool`, `on_change: EventHandler<String>`.

## Forms & Validation (`inputs::form`)

- `Form`: Handles `<form onsubmit>` (`Enter` key submit), optional `error_summary: Option<String>`, and `footer: Option<Element>`.
- `FormField`: Wraps any input control with `label: String`, `required: bool`, `error: Option<String>` (applies invalid border ring and `role="alert"` message), and `hint: Option<String>`.
- `ValidationRule` & helpers:
  - `ValidationRule::required()`, `min_len(n)`, `max_len(n)`, `email()`, `range(min, max)`.
  - `validate_field(value, &rules) -> Option<String>` and `validate_form_fields(&[(id, val, &rules)])`.

## Date & Time Pickers (`datetime`)

- `DatePicker` / `TimePicker` / `FloatingDateTimePicker`: `value_iso: String` (ISO-8601), `label: Option<String>`, `on_change_iso: EventHandler<String>`.
- `CalendarView`: `value_iso: String`, `on_change_iso: EventHandler<String>`.
- `DateRangePicker`: `value: DateRangeValue`, `on_change: EventHandler<DateRangeValue>`.
- `ActivityHeatmap`: `title: String`, `unit_label: String`, `days: Vec<HeatmapDay>`.

## Color, Knobs & Shortcut Controls

- `ColorSwatchPicker` / `ColorSwatchPopover`: `value: String` (`#rrggbb`), `on_change: EventHandler<String>`.
- `HsvColorPicker`: `value: HsvaColor`, `on_change: Option<EventHandler<HsvaColor>>`.
- `GradientBarEditor`: `value: GradientSpec`, `on_change: Option<EventHandler<GradientSpec>>`.
- `LevelsHistogram`: `bins: Vec<f32>`, `value: LevelsParams`, `on_change: Option<EventHandler<LevelsParams>>`.
- `ColorHarmonyStrip`: `seed_hex: String`, `default_rule: HarmonyRule`, `on_pick_hex: Option<EventHandler<String>>`.
- `RotaryKnob` / `AngleDial`: `label: String`, `value: f64`, `min: f64`, `max: f64`, `default_value: Option<f64>`, `unit: String`, `on_change: Option<EventHandler<f64>>`.
- `XyVectorPad`: `label: String`, `value: (f64, f64)`, `x_range: (f64, f64)`, `y_range: (f64, f64)`, `on_change: Option<EventHandler<(f64, f64)>>`.
- `HotkeyRecorder`: `value: ShortcutChord`, `label: Option<String>`, `on_change: EventHandler<ShortcutChord>`.
