# Changelog

## 0.2.0

Breaking release. The crate is now a Cargo workspace, composite widgets are configured before they
are built, and every composite widget exposes a `*Style` struct for sub-part styling.

### Migrating from 0.1.x

| 0.1.x | 0.2.0 |
| :--- | :--- |
| `ui.toggle(..).switch_size(w, h)` / `.track_bg(c)` / `.thumb_bg(c)` / `.track_bd(w, c)` | `ui.add(Toggle::new(label, &mut v).switch_size(w, h).track_bg(c) ...)` |
| `ui.checkbox(..).box_size(s)` / `.track_bg(c)` / `.track_bd(w, c)` | `ui.add(Checkbox::new(label, &mut v).box_size(s) ...)` |
| `ui.slider(..).track_h(h)` / `.thumb_size(d)` / `.compact()` | `ui.add(Slider::new(label, &mut v, range).track_h(h).thumb_size(d).compact())` (same on `RangeSlider`) |
| `ui.hsplit(..).divider_size(px)` | `SplitPane::horizontal(..).divider_size(px).show(ui, a, b)` |
| `ui.code_block(code).highlight(lang).line_numbers().copyable()` | `ui.add(CodeBlock::new(code).highlight(lang).line_numbers(true).copyable(true))` |
| `ui.textarea(..).submit_on_enter()` | `ui.add(TextArea::new(id, &mut state).submit_on_enter(true))` |
| `if *ui.btn("x") { .. }` / `ui.toggle(..) == true` (`Deref<bool>`, `PartialEq<bool>` on `StyleBuilder`) | `.clicked()` / `.changed()` |
| `UiContext::with_arena_capacity`, `ui.arena()`, `ui.arena_high_water_mark()`, `FrameArena` | Removed (the arena was unused). Layout uses safe frame-cleared pools. |
| `PerfStats::arena_used_bytes` / `arena_capacity_bytes` / `arena_high_water_bytes` | `pool_used_bytes` / `pool_capacity_bytes` / `pool_high_water_bytes` |
| `src/os/http.rs`, `src/os/ws.rs` (source paths) | `crates/lumenic-net`; the public types are still re-exported from `lumenic` |

Plain shorthands (`ui.btn`, `ui.toggle`, `ui.checkbox`, `ui.slider`, `ui.input`, `ui.textarea`,
`ui.code_block`, ...) keep their signatures.

### Behavior changes
- An explicit `.align_self(..)` now overrides the cross-axis stretch of container nodes. Previously
  containers (including `Dropdown`, `DatePicker`, `MultiSelect`, `btn_with` triggers) always filled
  the cross axis and `align_self` was ignored. The default (no `align_self`) still stretches.
- `Role::Button` text with an explicit `TextAlign::Center` / `Right` is no longer shifted twice.
- `Escape` inside an `InlineEdit` reverts the edit without also dismissing the enclosing overlay.
- `ui.spring` / `ui.anim` state keyed by labels that no layout node uses is no longer pruned while
  still in use.
- `inspect_to_files` snaps springs and tweens to their targets so animated overlays render at rest.

### Added
- `TextInputResponse` (from `input`, `password_input`, `textarea`, `TextInput`, `TextArea`) exposes
  `clicked()`, `double_clicked()` and `right_clicked()`. `clicked()` fires on every pointer tap,
  including taps on an already-focused input, so hosts can reopen an on-screen keyboard.
- Workspace crates: `lumenic-core` (types, ids, physics, text editing, rich spans), `lumenic-net`
  (HTTP/1.1 + WebSocket, feature `network`), `lumenic-md` (Markdown + syntax highlighting,
  feature `markdown`). Optional `a11y` feature (AccessKit).
- `Widget` trait + `UiContext::add` for third-party widgets; reusable `BoxStyle` tokens.
- Typed builders: `Button`, `Toggle`, `Checkbox`, `Radio`, `RadioGroup`, `Slider`, `RangeSlider`,
  `NumberInput<T>`, `TextInput`, `TextArea`, `SplitPane`, `Dropdown`, `Combobox`, `ColorPicker`,
  `CodeBlock`, `Markdown`, `Keybind`, `KeybindChord`, `ProgressBar`, `Spinner`, `Tabs`,
  `SegmentedControl`, `CollapsingHeader`, `Accordion`, `TreeNode`, `MenuBar`, `Modal`.
- New widgets: `Popover`, `Drawer`, `CommandPalette`, `SearchInput`, `FormField`, `Chip`,
  `MultiSelect`, `TagInput`, `Alert`, `InlineEdit`, `Breadcrumb`, `Pagination`, `Stepper`,
  `DatePicker`, `TimePicker` (pure-std `CalendarDate` / `TimeOfDay`), `Knob`, `XyPad`, `LineChart`,
  `BarChart`, `VirtualTree`, `DockArea`.
- Style structs for sub-part styling: `TabsStyle`, `CollapsingStyle`, `TreeStyle`, `MenuStyle`,
  `ColorPickerStyle`, `MarkdownStyle`, `SyntaxPalette`, `TooltipStyle`, `DragGhostStyle`, and one
  `*Style` per new widget.
- Real `cosmic-text` hit-testing, caret, selection, soft-wrap navigation and IME cursor area for
  text inputs; delta undo/redo.
- In-UI drag and drop (`drag_source`, `drop_target`), menu bar and submenus, touch input,
  `z_index` in `zstack`, opt-in `transition_ms`, strikethrough spans, vector `StrokeSegment` icons.
