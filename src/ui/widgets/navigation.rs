//! Navigation and date/time widgets: [`Breadcrumb`], [`Pagination`], [`Stepper`], [`DatePicker`],
//! and [`TimePicker`], plus the pure-`std` [`CalendarDate`] / [`TimeOfDay`] value types.

use super::*;
use crate::sys::id::WidgetId;
use crate::ui::context::Widget;
// Calendar math
/// Smallest supported year for [`CalendarDate`].
const MIN_YEAR: i32 = 1;
/// Largest supported year for [`CalendarDate`].
const MAX_YEAR: i32 = 9999;

const ENGLISH_MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const ENGLISH_WEEKDAYS: [&str; 7] = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"];

// Howard Hinnant's `days_from_civil`: days relative to 1970-01-01 in the proleptic Gregorian calendar.
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

// Inverse of `days_from_civil`.
fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// A proleptic Gregorian calendar date (`0001-01-01` ..= `9999-12-31`) with pure-`std` arithmetic.
///
/// Ordering compares chronologically. Months and days are 1-based.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CalendarDate {
    year: i32,
    month: u8,
    day: u8,
}

impl Default for CalendarDate {
    fn default() -> Self {
        Self::UNIX_EPOCH
    }
}

impl CalendarDate {
    /// `1970-01-01`.
    pub const UNIX_EPOCH: Self = Self {
        year: 1970,
        month: 1,
        day: 1,
    };
    /// Earliest representable date, `0001-01-01`.
    pub const MIN: Self = Self {
        year: MIN_YEAR,
        month: 1,
        day: 1,
    };
    /// Latest representable date, `9999-12-31`.
    pub const MAX: Self = Self {
        year: MAX_YEAR,
        month: 12,
        day: 31,
    };

    /// Creates a date, returning `None` if the year is outside `1..=9999` or the month/day is invalid.
    pub fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        if !(MIN_YEAR..=MAX_YEAR).contains(&year) || !(1..=12).contains(&month) {
            return None;
        }
        (day >= 1 && day <= Self::days_in_month(year, month)).then_some(Self { year, month, day })
    }

    /// Creates a date, clamping year to `1..=9999`, month to `1..=12`, and day to the month length.
    pub fn new_clamped(year: i32, month: u8, day: u8) -> Self {
        let year = year.clamp(MIN_YEAR, MAX_YEAR);
        let month = month.clamp(1, 12);
        let day = day.clamp(1, Self::days_in_month(year, month));
        Self { year, month, day }
    }

    /// Returns the calendar year.
    pub fn year(self) -> i32 {
        self.year
    }

    /// Returns the 1-based month (`1` = January).
    pub fn month(self) -> u8 {
        self.month
    }

    /// Returns the 1-based day of the month.
    pub fn day(self) -> u8 {
        self.day
    }

    /// Returns `true` if `year` is a Gregorian leap year.
    pub fn is_leap_year(year: i32) -> bool {
        (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
    }

    /// Returns the number of days in `month` of `year` (`0` for an invalid month).
    pub fn days_in_month(year: i32, month: u8) -> u8 {
        match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if Self::is_leap_year(year) => 29,
            2 => 28,
            _ => 0,
        }
    }

    /// Returns the day of week via Sakamoto's method (`0` = Sunday ..= `6` = Saturday).
    pub fn weekday(self) -> u8 {
        const T: [i64; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
        let m = usize::from(self.month.clamp(1, 12));
        let y = i64::from(self.year) - i64::from(m < 3);
        let w = (y + y.div_euclid(4) - y.div_euclid(100)
            + y.div_euclid(400)
            + T[m - 1]
            + i64::from(self.day))
        .rem_euclid(7);
        // `rem_euclid(7)` is always in `0..7`.
        w as u8
    }

    /// Returns the number of days since `1970-01-01` (negative before the epoch).
    pub fn days_since_epoch(self) -> i64 {
        days_from_civil(
            i64::from(self.year),
            i64::from(self.month),
            i64::from(self.day),
        )
    }

    /// Builds a date from days since `1970-01-01`, saturating to [`CalendarDate::MIN`] / [`CalendarDate::MAX`].
    pub fn from_days_since_epoch(days: i64) -> Self {
        let lo = Self::MIN.days_since_epoch();
        let hi = Self::MAX.days_since_epoch();
        let (y, m, d) = civil_from_days(days.clamp(lo, hi));
        Self {
            year: i32::try_from(y).unwrap_or(MAX_YEAR),
            month: u8::try_from(m).unwrap_or(1),
            day: u8::try_from(d).unwrap_or(1),
        }
    }

    /// Builds the UTC calendar date for a Unix timestamp in seconds.
    pub fn from_unix_seconds(secs: i64) -> Self {
        Self::from_days_since_epoch(secs.div_euclid(86_400))
    }

    /// Returns this date shifted by `days` (saturating at the supported range).
    pub fn add_days(self, days: i64) -> Self {
        Self::from_days_since_epoch(self.days_since_epoch().saturating_add(days))
    }

    /// Returns this date shifted by `months`, clamping the day to the target month length.
    pub fn add_months(self, months: i32) -> Self {
        let idx = i64::from(self.year) * 12 + i64::from(self.month) - 1 + i64::from(months);
        let lo = i64::from(MIN_YEAR) * 12;
        let hi = i64::from(MAX_YEAR) * 12 + 11;
        if idx < lo {
            return Self::MIN;
        }
        if idx > hi {
            return Self::MAX;
        }
        let year = i32::try_from(idx.div_euclid(12)).unwrap_or(MAX_YEAR);
        let month = u8::try_from(idx.rem_euclid(12) + 1).unwrap_or(1);
        Self::new_clamped(year, month, self.day)
    }

    /// Returns the first day of this date's month.
    pub fn first_of_month(self) -> Self {
        Self { day: 1, ..self }
    }

    /// Returns the last day of this date's month.
    pub fn last_of_month(self) -> Self {
        Self {
            day: Self::days_in_month(self.year, self.month),
            ..self
        }
    }

    /// Clamps this date into `[min, max]`; `None` bounds are open. If `min > max`, `min` wins.
    pub fn clamp_range(self, min: Option<Self>, max: Option<Self>) -> Self {
        let mut d = self;
        if let Some(hi) = max {
            d = d.min(hi);
        }
        if let Some(lo) = min {
            d = d.max(lo);
        }
        d
    }

    /// Returns `true` if this date lies within `[min, max]` (open bounds when `None`).
    pub fn in_range(self, min: Option<Self>, max: Option<Self>) -> bool {
        !matches!(min, Some(lo) if self < lo) && !matches!(max, Some(hi) if self > hi)
    }

    fn packed(self) -> Option<usize> {
        usize::try_from(self.days_since_epoch() - Self::MIN.days_since_epoch()).ok()
    }

    fn from_packed(p: usize) -> Option<Self> {
        let off = i64::try_from(p).ok()?;
        Some(Self::from_days_since_epoch(
            Self::MIN.days_since_epoch().checked_add(off)?,
        ))
    }
}

impl core::fmt::Display for CalendarDate {
    /// Formats as ISO 8601 `YYYY-MM-DD`.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// A wall-clock time of day (`00:00:00` ..= `23:59:59`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TimeOfDay {
    hour: u8,
    minute: u8,
    second: u8,
}

impl TimeOfDay {
    /// Midnight, `00:00:00`.
    pub const MIDNIGHT: Self = Self {
        hour: 0,
        minute: 0,
        second: 0,
    };

    /// Creates a time, returning `None` if any component is out of range.
    pub fn new(hour: u8, minute: u8, second: u8) -> Option<Self> {
        (hour < 24 && minute < 60 && second < 60).then_some(Self {
            hour,
            minute,
            second,
        })
    }

    /// Returns the 24-hour clock hour (`0..=23`).
    pub fn hour(self) -> u8 {
        self.hour
    }

    /// Returns the minute (`0..=59`).
    pub fn minute(self) -> u8 {
        self.minute
    }

    /// Returns the second (`0..=59`).
    pub fn second(self) -> u8 {
        self.second
    }

    /// Returns the 12-hour clock hour (`1..=12`) and `true` for PM.
    pub fn hour12(self) -> (u8, bool) {
        let h = self.hour % 12;
        (if h == 0 { 12 } else { h }, self.hour >= 12)
    }

    /// Returns seconds elapsed since midnight.
    pub fn seconds_since_midnight(self) -> u32 {
        u32::from(self.hour) * 3600 + u32::from(self.minute) * 60 + u32::from(self.second)
    }

    /// Builds a time from seconds since midnight, wrapping modulo 24 hours.
    pub fn from_seconds_since_midnight(secs: i64) -> Self {
        let s = secs.rem_euclid(86_400);
        Self {
            hour: (s / 3600) as u8,
            minute: ((s / 60) % 60) as u8,
            second: (s % 60) as u8,
        }
    }

    /// Returns this time shifted by `secs`, wrapping around midnight.
    pub fn add_seconds(self, secs: i64) -> Self {
        Self::from_seconds_since_midnight(i64::from(self.seconds_since_midnight()) + secs)
    }
}

impl core::fmt::Display for TimeOfDay {
    /// Formats as 24-hour `HH:MM:SS`.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{:02}:{:02}:{:02}", self.hour, self.minute, self.second)
    }
}
// Shared primitives
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Chevron {
    Left,
    Right,
    Up,
    Down,
}

fn chevron_segments(dir: Chevron, color: Color, size: f32) -> Vec<StrokeSegment> {
    let width = (1.6 / size.max(8.0)).clamp(0.08, 0.22);
    let (a, b, c) = match dir {
        Chevron::Left => ([0.61, 0.26], [0.37, 0.50], [0.61, 0.74]),
        Chevron::Right => ([0.39, 0.26], [0.63, 0.50], [0.39, 0.74]),
        Chevron::Up => ([0.26, 0.61], [0.50, 0.37], [0.74, 0.61]),
        Chevron::Down => ([0.26, 0.39], [0.50, 0.63], [0.74, 0.39]),
    };
    vec![
        StrokeSegment {
            p0: a,
            p1: b,
            width,
            color,
        },
        StrokeSegment {
            p0: b,
            p1: c,
            width,
            color,
        },
    ]
}

fn cross_segments(color: Color) -> Vec<StrokeSegment> {
    let width = 2.0 / 18.0;
    vec![
        StrokeSegment {
            p0: [0.33, 0.33],
            p1: [0.67, 0.67],
            width,
            color,
        },
        StrokeSegment {
            p0: [0.67, 0.33],
            p1: [0.33, 0.67],
            width,
            color,
        },
    ]
}

/// Derives a stable child id `parent / index / tag` from the current id scope.
fn derive_id(ui: &mut UiContext, parent: WidgetId, index: u64, tag: &str) -> WidgetId {
    ui.ids.push_u64(parent.0);
    ui.ids.push_u64(index);
    let id = ui.ids.id(tag);
    ui.ids.pop_id();
    ui.ids.pop_id();
    id
}

/// Returns `true` (and consumes the click) if `id` was clicked or keyboard-activated this frame.
fn take_activation(ui: &mut UiContext, id: WidgetId) -> bool {
    let hit = !ui.prev_disabled_ids.contains(&id)
        && (ui.clicked_id == Some(id) || ui.activated_id == Some(id));
    if hit {
        ui.consume_click();
    }
    hit
}

/// Emits a text button leaf with an explicit id (independent of the container id scope).
fn id_button<'u>(
    ui: &'u mut UiContext,
    id: WidgetId,
    text: &str,
    enabled: bool,
) -> StyleBuilder<'u> {
    let _ = ui.ids.register_interactive(id);
    let mut node = LayoutNode::new_leaf(id, Role::Button, String::from(text));
    node.payload = NodePayload::Text(String::from(text));
    node.style.font_size = Some(ui.theme.font_size);
    node.style.fg = Some(ui.theme.text);
    node.style.text_align = TextAlign::Center;
    node.enabled = enabled;
    node.focusable = enabled;
    node.hit_testable = enabled;
    let idx = ui.alloc_node(node, true);
    StyleBuilder {
        ui,
        node_idx: idx,
        changed: false,
    }
}

/// Emits a normalized vector-segment leaf of `size x size`; interactive when `id` is given.
fn segments_leaf<'u>(
    ui: &'u mut UiContext,
    id: Option<WidgetId>,
    label: &str,
    segments: Vec<StrokeSegment>,
    size: f32,
    enabled: bool,
) -> StyleBuilder<'u> {
    let interactive = id.is_some();
    let nid = id.unwrap_or_else(|| ui.ids.id(label));
    if interactive {
        let _ = ui.ids.register_interactive(nid);
    }
    let role = if interactive {
        Role::Button
    } else {
        Role::Container
    };
    let mut node = LayoutNode::new_leaf(nid, role, String::from(label));
    node.style.width = Some(size);
    node.style.height = Some(size);
    node.payload = NodePayload::Segments {
        segments,
        normalized: true,
    };
    node.intrinsic_w = size;
    node.intrinsic_h = size;
    node.content_w = size;
    node.content_h = size;
    node.enabled = enabled;
    node.focusable = interactive && enabled;
    node.hit_testable = interactive && enabled;
    let idx = ui.alloc_node(node, true);
    StyleBuilder {
        ui,
        node_idx: idx,
        changed: false,
    }
}
// Breadcrumb
/// Visual overrides for [`Breadcrumb`]. `None` fields inherit from the active [`Theme`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BreadcrumbStyle {
    /// Text color of clickable ancestor segments (defaults to `theme.text_muted`).
    pub fg: Option<Color>,
    /// Text color of the current (last) segment and hovered segments (defaults to `theme.text`).
    pub current_fg: Option<Color>,
    /// Hover background of clickable segments (defaults to `theme.surface_alt`).
    pub hover_bg: Option<Color>,
    /// Separator and `...` collapse marker color (defaults to `theme.text_muted`).
    pub separator_color: Option<Color>,
    /// Font size in logical points (defaults to `theme.font_size`).
    pub font_size: Option<f32>,
    /// `[horizontal, vertical]` segment padding (defaults to `[6.0, 3.0]`).
    pub item_padding: Option<[f32; 2]>,
    /// Segment corner radius (defaults to `theme.radius - 2.0`).
    pub item_radius: Option<f32>,
    /// Spacing between segments and separators (defaults to `4.0`).
    pub gap: Option<f32>,
    /// Vector chevron separator size in logical points (defaults to `font_size`).
    pub chevron_size: Option<f32>,
    /// Outer container background (none by default).
    pub bg: Option<Color>,
}

impl BreadcrumbStyle {
    /// Creates an empty style inheriting every value from the active [`Theme`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Overrides the ancestor segment text color.
    pub fn fg(mut self, color: Color) -> Self {
        self.fg = Some(color);
        self
    }

    /// Overrides the current segment and hover text color.
    pub fn current_fg(mut self, color: Color) -> Self {
        self.current_fg = Some(color);
        self
    }

    /// Overrides the segment hover background.
    pub fn hover_bg(mut self, color: Color) -> Self {
        self.hover_bg = Some(color);
        self
    }

    /// Overrides the separator and collapse marker color.
    pub fn separator_color(mut self, color: Color) -> Self {
        self.separator_color = Some(color);
        self
    }

    /// Overrides the font size in logical points.
    pub fn font_size(mut self, pt: f32) -> Self {
        self.font_size = Some(pt.max(1.0));
        self
    }

    /// Overrides `[horizontal, vertical]` segment padding.
    pub fn item_padding(mut self, px: f32, py: f32) -> Self {
        self.item_padding = Some([px.max(0.0), py.max(0.0)]);
        self
    }

    /// Overrides the segment corner radius.
    pub fn item_radius(mut self, radius: f32) -> Self {
        self.item_radius = Some(radius.max(0.0));
        self
    }

    /// Overrides spacing between segments and separators.
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = Some(gap);
        self
    }

    /// Overrides the vector chevron separator size.
    pub fn chevron_size(mut self, size: f32) -> Self {
        self.chevron_size = Some(size.max(4.0));
        self
    }

    /// Sets the outer container background.
    pub fn bg(mut self, color: Color) -> Self {
        self.bg = Some(color);
        self
    }
}

/// Visible breadcrumb slots: `Some(index)` for a segment, `None` for the `...` collapse marker.
fn breadcrumb_slots(len: usize, max_visible: Option<usize>) -> Vec<Option<usize>> {
    match max_visible {
        Some(max) if max >= 2 && len > max => {
            let tail = max - 1;
            let mut v = Vec::with_capacity(max + 1);
            v.push(Some(0));
            v.push(None);
            v.extend((len - tail..len).map(Some));
            v
        }
        _ => (0..len).map(Some).collect(),
    }
}

/// Configure-before-build breadcrumb trail over path segments.
///
/// Ancestor segments are clickable; the last segment is the current location.
/// [`Breadcrumb::show`] returns the index of the segment clicked this frame.
pub struct Breadcrumb<'a> {
    id_label: &'a str,
    segments: &'a [&'a str],
    separator: Option<&'a str>,
    max_visible: Option<usize>,
    style: BreadcrumbStyle,
    enabled: bool,
}

impl<'a> Breadcrumb<'a> {
    /// Creates a breadcrumb trail over `segments` (root first).
    pub fn new(id_label: &'a str, segments: &'a [&'a str]) -> Self {
        Self {
            id_label,
            segments,
            separator: None,
            max_visible: None,
            style: BreadcrumbStyle::default(),
            enabled: true,
        }
    }

    /// Uses `text` (for example `"/"`) as the separator instead of the default vector chevron.
    pub fn separator(mut self, text: &'a str) -> Self {
        self.separator = Some(text);
        self
    }

    /// Collapses middle segments into `...` when more than `max` (minimum `2`) segments exist,
    /// keeping the root and the last `max - 1` segments.
    pub fn max_visible(mut self, max: usize) -> Self {
        self.max_visible = Some(max.max(2));
        self
    }

    /// Sets visual overrides.
    pub fn style(mut self, style: BreadcrumbStyle) -> Self {
        self.style = style;
        self
    }

    /// Sets whether segments are clickable.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Emits the breadcrumb and returns the clicked segment index, if any.
    pub fn show(self, ui: &mut UiContext) -> Option<usize> {
        let id = ui.ids.id(self.id_label);
        let enabled = self.enabled && ui.is_scope_enabled();
        let theme = ui.theme;
        let st = &self.style;
        let fg = st.fg.unwrap_or(theme.text_muted);
        let current_fg = st.current_fg.unwrap_or(theme.text);
        let hover_bg = st.hover_bg.unwrap_or(theme.surface_alt);
        let sep_col = st.separator_color.unwrap_or(theme.text_muted);
        let font_size = st.font_size.unwrap_or(theme.font_size);
        let [px, py] = st.item_padding.unwrap_or([6.0, 3.0]);
        let radius = st.item_radius.unwrap_or((theme.radius - 2.0).max(0.0));
        let gap = st.gap.unwrap_or(4.0);
        let chevron = st.chevron_size.unwrap_or(font_size);
        let slots = breadcrumb_slots(self.segments.len(), self.max_visible);
        let ids: Vec<WidgetId> = slots
            .iter()
            .map(|s| derive_id(ui, id, s.map_or(u64::MAX, |i| i as u64), "__crumb__"))
            .collect();
        let last = self.segments.len().saturating_sub(1);

        let mut picked = None;
        for (slot, &sid) in slots.iter().zip(&ids) {
            if let Some(i) = *slot {
                if enabled && i != last && take_activation(ui, sid) {
                    picked = Some(i);
                }
            }
        }

        let segments = self.segments;
        let separator = self.separator;
        let mut b = ui.container_with_id(AxisKind::Row, self.id_label, id, |ui| {
            for (n, (slot, &sid)) in slots.iter().zip(&ids).enumerate() {
                ui.ids.push_u64(n as u64);
                if n > 0 {
                    match separator {
                        Some(text) => {
                            ui.txt(text).fg(sep_col).sz(font_size);
                        }
                        None => {
                            segments_leaf(
                                ui,
                                None,
                                "__crumb_sep__",
                                chevron_segments(Chevron::Right, sep_col, chevron),
                                chevron,
                                true,
                            );
                        }
                    }
                }
                match *slot {
                    None => {
                        ui.txt("...").fg(sep_col).sz(font_size);
                    }
                    Some(i) if i == last => {
                        ui.txt(segments[i])
                            .fg(current_fg)
                            .sz(font_size)
                            .semibold()
                            .px(px)
                            .py(py);
                    }
                    Some(i) => {
                        let mut btn = id_button(ui, sid, segments[i], enabled)
                            .fg(if enabled { fg } else { theme.text_muted })
                            .sz(font_size)
                            .px(px)
                            .py(py)
                            .r(radius);
                        if enabled {
                            btn = btn.hover_bg(hover_bg).hover_fg(current_fg);
                        }
                        let _ = btn;
                    }
                }
                ui.ids.pop_id();
            }
        });
        b = b.gap(gap).align_center();
        if let Some(bg) = st.bg {
            b = b.bg(bg);
        }
        let _ = b;
        picked
    }
}
// Pagination
/// Visual overrides for [`Pagination`]. `None` fields inherit from the active [`Theme`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PaginationStyle {
    /// Inactive page button background (defaults to transparent).
    pub item_bg: Option<Color>,
    /// Inactive page button text color (defaults to `theme.text`).
    pub item_fg: Option<Color>,
    /// Page button hover background (defaults to `theme.surface_alt`).
    pub hover_bg: Option<Color>,
    /// Current page background (defaults to `theme.primary`).
    pub active_bg: Option<Color>,
    /// Current page text color (defaults to `theme.on_primary`).
    pub active_fg: Option<Color>,
    /// Page button border `(width, color)` (none by default).
    pub item_border: Option<(f32, Color)>,
    /// Page button corner radius (defaults to `theme.radius`).
    pub item_radius: Option<f32>,
    /// Square page button size in logical points (defaults to `32.0`).
    pub item_size: Option<f32>,
    /// Spacing between buttons (defaults to `4.0`).
    pub gap: Option<f32>,
    /// Font size in logical points (defaults to `theme.font_size`).
    pub font_size: Option<f32>,
    /// Ellipsis and disabled Prev/Next color (defaults to `theme.text_muted`).
    pub muted_fg: Option<Color>,
}

impl PaginationStyle {
    /// Creates an empty style inheriting every value from the active [`Theme`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Overrides the inactive page background.
    pub fn item_bg(mut self, color: Color) -> Self {
        self.item_bg = Some(color);
        self
    }

    /// Overrides the inactive page text color.
    pub fn item_fg(mut self, color: Color) -> Self {
        self.item_fg = Some(color);
        self
    }

    /// Overrides the page hover background.
    pub fn hover_bg(mut self, color: Color) -> Self {
        self.hover_bg = Some(color);
        self
    }

    /// Overrides the current page background.
    pub fn active_bg(mut self, color: Color) -> Self {
        self.active_bg = Some(color);
        self
    }

    /// Overrides the current page text color.
    pub fn active_fg(mut self, color: Color) -> Self {
        self.active_fg = Some(color);
        self
    }

    /// Sets a page button border.
    pub fn item_border(mut self, width: f32, color: Color) -> Self {
        self.item_border = Some((width.max(0.0), color));
        self
    }

    /// Overrides the page button corner radius.
    pub fn item_radius(mut self, radius: f32) -> Self {
        self.item_radius = Some(radius.max(0.0));
        self
    }

    /// Overrides the square page button size.
    pub fn item_size(mut self, size: f32) -> Self {
        self.item_size = Some(size.max(12.0));
        self
    }

    /// Overrides spacing between buttons.
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = Some(gap);
        self
    }

    /// Overrides the font size.
    pub fn font_size(mut self, pt: f32) -> Self {
        self.font_size = Some(pt.max(1.0));
        self
    }

    /// Overrides the ellipsis and disabled arrow color.
    pub fn muted_fg(mut self, color: Color) -> Self {
        self.muted_fg = Some(color);
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PageItem {
    Page(usize),
    Ellipsis,
}

/// Computes the zero-based page bar: first, last, `siblings` around `current`, and ellipsis gaps.
///
/// Output length is constant (`2 * siblings + 5`) once `total` exceeds it, so the bar never jitters.
fn pagination_items(current: usize, total: usize, siblings: usize) -> Vec<PageItem> {
    if total == 0 {
        return Vec::new();
    }
    let current = current.min(total - 1);
    let slots = siblings.saturating_mul(2).saturating_add(5);
    if total <= slots {
        return (0..total).map(PageItem::Page).collect();
    }
    let last = total - 1;
    let run = slots - 2;
    let left = current.saturating_sub(siblings).max(1);
    let right = current.saturating_add(siblings).min(last - 1);
    let show_left = left > 2;
    let show_right = right + 3 <= last;
    let mut v = Vec::with_capacity(slots);
    match (show_left, show_right) {
        (false, _) => {
            v.extend((0..run).map(PageItem::Page));
            v.push(PageItem::Ellipsis);
            v.push(PageItem::Page(last));
        }
        (true, false) => {
            v.push(PageItem::Page(0));
            v.push(PageItem::Ellipsis);
            v.extend((total - run..total).map(PageItem::Page));
        }
        (true, true) => {
            v.push(PageItem::Page(0));
            v.push(PageItem::Ellipsis);
            v.extend((left..=right).map(PageItem::Page));
            v.push(PageItem::Ellipsis);
            v.push(PageItem::Page(last));
        }
    }
    v
}

/// Configure-before-build page bar with Prev/Next arrows, ellipsis gaps, and
/// `Left`/`Right`/`Home`/`End` keyboard navigation while any of its buttons is focused.
///
/// `current` is zero-based; buttons display `current + 1`.
pub struct Pagination<'a> {
    id_label: &'a str,
    current: &'a mut usize,
    total_pages: usize,
    sibling_count: usize,
    show_prev_next: bool,
    style: PaginationStyle,
    enabled: bool,
}

impl<'a> Pagination<'a> {
    /// Creates a page bar bound to zero-based `current` over `total_pages`.
    pub fn new(id_label: &'a str, current: &'a mut usize, total_pages: usize) -> Self {
        Self {
            id_label,
            current,
            total_pages,
            sibling_count: 1,
            show_prev_next: true,
            style: PaginationStyle::default(),
            enabled: true,
        }
    }

    /// Sets how many pages are shown on each side of the current page (default `1`).
    pub fn sibling_count(mut self, count: usize) -> Self {
        self.sibling_count = count.min(64);
        self
    }

    /// Shows or hides the Prev/Next arrow buttons (`true` by default).
    pub fn show_prev_next(mut self, show: bool) -> Self {
        self.show_prev_next = show;
        self
    }

    /// Sets visual overrides.
    pub fn style(mut self, style: PaginationStyle) -> Self {
        self.style = style;
        self
    }

    /// Sets whether the page bar is interactive.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Emits the page bar and returns its [`StyleBuilder`] (with `.changed()`).
    pub fn show(self, ui: &mut UiContext) -> StyleBuilder<'_> {
        let id = ui.ids.id(self.id_label);
        let total = self.total_pages;
        let enabled = self.enabled && ui.is_scope_enabled();
        let disabled_prev = !enabled || ui.prev_disabled_ids.contains(&id);
        let sib = self.sibling_count;
        *self.current = if total == 0 {
            0
        } else {
            (*self.current).min(total - 1)
        };
        let start = *self.current;
        let prev_id = derive_id(ui, id, 0, "__page_prev__");
        let next_id = derive_id(ui, id, 0, "__page_next__");
        let page_id = |ui: &mut UiContext, p: usize| derive_id(ui, id, p as u64, "__page__");

        let mut cur = start;
        if !disabled_prev && total > 0 {
            if self.show_prev_next && take_activation(ui, prev_id) {
                cur = cur.saturating_sub(1);
            }
            if self.show_prev_next && take_activation(ui, next_id) {
                cur = (cur + 1).min(total - 1);
            }
            let mut focused_page = false;
            for item in pagination_items(start, total, sib) {
                if let PageItem::Page(p) = item {
                    let pid = page_id(ui, p);
                    if take_activation(ui, pid) {
                        cur = p;
                    }
                    focused_page |= ui.focused_id == Some(pid);
                }
            }
            let focused_arrow = ui.focused_id.is_some()
                && (ui.focused_id == Some(prev_id) || ui.focused_id == Some(next_id));
            if focused_page || focused_arrow {
                let key_target = match ui.last_key_pressed {
                    Some(Key::Left) => Some(cur.saturating_sub(1)),
                    Some(Key::Right) => Some((cur + 1).min(total - 1)),
                    Some(Key::Home) => Some(0),
                    Some(Key::End) => Some(total - 1),
                    _ => None,
                };
                if let Some(t) = key_target {
                    cur = t;
                    if focused_page {
                        ui.focused_id = Some(page_id(ui, t));
                        ui.focus_visible = true;
                    }
                }
            }
        }
        let changed = cur != start;
        *self.current = cur;

        let theme = ui.theme;
        let st = &self.style;
        let item_bg = st.item_bg.unwrap_or(Color::TRANSPARENT);
        let item_fg = st.item_fg.unwrap_or(theme.text);
        let hover_bg = st.hover_bg.unwrap_or(theme.surface_alt);
        let active_bg = st.active_bg.unwrap_or(theme.primary);
        let active_fg = st.active_fg.unwrap_or(theme.on_primary);
        let muted = st.muted_fg.unwrap_or(theme.text_muted);
        let radius = st.item_radius.unwrap_or(theme.radius);
        let size = st.item_size.unwrap_or(32.0);
        let gap = st.gap.unwrap_or(4.0);
        let font_size = st.font_size.unwrap_or(theme.font_size);
        let border = st.item_border;
        let items: Vec<(PageItem, WidgetId)> = pagination_items(cur, total, sib)
            .into_iter()
            .map(|it| match it {
                PageItem::Page(p) => (it, page_id(ui, p)),
                PageItem::Ellipsis => (it, id),
            })
            .collect();
        let show_arrows = self.show_prev_next && total > 0;
        let arrow = |ui: &mut UiContext, aid: WidgetId, label: &str, dir: Chevron, ok: bool| {
            let col = if ok { item_fg } else { muted };
            let mut b = segments_leaf(
                ui,
                Some(aid),
                label,
                chevron_segments(dir, col, size),
                size,
                ok,
            )
            .bg(item_bg)
            .r(radius);
            if ok {
                b = b.hover_bg(hover_bg);
            }
            if let Some((w, c)) = border {
                b = b.bd(w, c);
            }
            let _ = b;
        };

        let mut b = ui.container_with_id(AxisKind::Row, self.id_label, id, |ui| {
            if show_arrows {
                arrow(
                    ui,
                    prev_id,
                    "Previous page",
                    Chevron::Left,
                    enabled && cur > 0,
                );
            }
            for (n, (item, pid)) in items.iter().enumerate() {
                match *item {
                    PageItem::Page(p) => {
                        let active = p == cur;
                        let text = (p + 1).to_string();
                        let mut btn = id_button(ui, *pid, &text, enabled)
                            .w(size)
                            .h(size)
                            .sz(font_size)
                            .r(radius)
                            .bg(if active { active_bg } else { item_bg })
                            .fg(if !enabled {
                                muted
                            } else if active {
                                active_fg
                            } else {
                                item_fg
                            });
                        if enabled && !active {
                            btn = btn.hover_bg(hover_bg);
                        }
                        if let Some((w, c)) = border {
                            btn = btn.bd(w, if active { active_bg } else { c });
                        }
                        if active {
                            btn = btn.semibold();
                        }
                        let _ = btn;
                    }
                    PageItem::Ellipsis => {
                        ui.ids.push_u64(n as u64);
                        ui.txt("...")
                            .w(size)
                            .fg(muted)
                            .sz(font_size)
                            .align(TextAlign::Center);
                        ui.ids.pop_id();
                    }
                }
            }
            if show_arrows {
                arrow(
                    ui,
                    next_id,
                    "Next page",
                    Chevron::Right,
                    enabled && cur + 1 < total,
                );
            }
        });
        let idx = b.node_idx;
        b.ui.nodes[idx].semantic_value = Some(format!("Page {} of {}", cur + 1, total));
        b = b.gap(gap).align_center();
        if !enabled {
            b = b.enabled(false);
        }
        b.changed = changed && enabled;
        b
    }
}
// Stepper
/// Progress state of a single [`Stepper`] step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StepStatus {
    /// Not yet reached.
    #[default]
    Pending,
    /// The current step.
    Active,
    /// Finished; clickable when the stepper allows navigation back.
    Complete,
    /// Failed validation or errored.
    Error,
}

impl StepStatus {
    fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Active => "active",
            Self::Complete => "complete",
            Self::Error => "error",
        }
    }
}

/// Visual overrides for [`Stepper`]. `None` fields inherit from the active [`Theme`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StepperStyle {
    /// Indicator circle diameter (defaults to `28.0`).
    pub circle_size: Option<f32>,
    /// Pending circle fill (defaults to `theme.surface_alt`).
    pub pending_bg: Option<Color>,
    /// Pending circle number/border color (defaults to `theme.text_muted`).
    pub pending_fg: Option<Color>,
    /// Active circle fill (defaults to `theme.primary`).
    pub active_bg: Option<Color>,
    /// Active circle number color (defaults to `theme.on_primary`).
    pub active_fg: Option<Color>,
    /// Complete circle fill (defaults to `theme.primary`).
    pub complete_bg: Option<Color>,
    /// Complete circle mark color (defaults to `theme.on_primary`).
    pub complete_fg: Option<Color>,
    /// Error circle fill (defaults to `#EF4444`).
    pub error_bg: Option<Color>,
    /// Error circle mark color (defaults to white).
    pub error_fg: Option<Color>,
    /// Connector color after incomplete steps (defaults to `theme.border`).
    pub connector_color: Option<Color>,
    /// Connector color after complete steps (defaults to `complete_bg`).
    pub connector_complete_color: Option<Color>,
    /// Connector thickness (defaults to `2.0`).
    pub connector_thickness: Option<f32>,
    /// Minimum connector length (defaults to `24.0`).
    pub connector_length: Option<f32>,
    /// Step label color (defaults to `theme.text_muted`; active and complete use `theme.text`).
    pub label_fg: Option<Color>,
    /// Active step label color (defaults to `theme.text`).
    pub active_label_fg: Option<Color>,
    /// Description text color (defaults to `theme.text_muted`).
    pub description_fg: Option<Color>,
    /// Label font size (defaults to `theme.font_size`).
    pub font_size: Option<f32>,
    /// Description font size (defaults to `font_size - 2.0`).
    pub description_size: Option<f32>,
    /// Hover background on clickable steps (defaults to `theme.surface_alt`).
    pub hover_bg: Option<Color>,
}

impl StepperStyle {
    /// Creates an empty style inheriting every value from the active [`Theme`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Overrides the indicator circle diameter.
    pub fn circle_size(mut self, size: f32) -> Self {
        self.circle_size = Some(size.max(8.0));
        self
    }

    /// Overrides pending circle fill and foreground.
    pub fn pending(mut self, bg: Color, fg: Color) -> Self {
        self.pending_bg = Some(bg);
        self.pending_fg = Some(fg);
        self
    }

    /// Overrides active circle fill and foreground.
    pub fn active(mut self, bg: Color, fg: Color) -> Self {
        self.active_bg = Some(bg);
        self.active_fg = Some(fg);
        self
    }

    /// Overrides complete circle fill and foreground.
    pub fn complete(mut self, bg: Color, fg: Color) -> Self {
        self.complete_bg = Some(bg);
        self.complete_fg = Some(fg);
        self
    }

    /// Overrides error circle fill and foreground.
    pub fn error(mut self, bg: Color, fg: Color) -> Self {
        self.error_bg = Some(bg);
        self.error_fg = Some(fg);
        self
    }

    /// Overrides connector colors before and after completion.
    pub fn connector_colors(mut self, idle: Color, complete: Color) -> Self {
        self.connector_color = Some(idle);
        self.connector_complete_color = Some(complete);
        self
    }

    /// Overrides connector thickness and minimum length.
    pub fn connector(mut self, thickness: f32, min_length: f32) -> Self {
        self.connector_thickness = Some(thickness.max(0.0));
        self.connector_length = Some(min_length.max(0.0));
        self
    }

    /// Overrides inactive and active label colors.
    pub fn label_colors(mut self, idle: Color, active: Color) -> Self {
        self.label_fg = Some(idle);
        self.active_label_fg = Some(active);
        self
    }

    /// Overrides the description text color.
    pub fn description_fg(mut self, color: Color) -> Self {
        self.description_fg = Some(color);
        self
    }

    /// Overrides label and description font sizes.
    pub fn font_sizes(mut self, label: f32, description: f32) -> Self {
        self.font_size = Some(label.max(1.0));
        self.description_size = Some(description.max(1.0));
        self
    }

    /// Overrides the hover background on clickable steps.
    pub fn hover_bg(mut self, color: Color) -> Self {
        self.hover_bg = Some(color);
        self
    }
}

/// Configure-before-build wizard progress indicator with numbered or checkmark circles,
/// connector lines, optional descriptions, and clickable completed steps.
///
/// Statuses default to `Complete` before [`Stepper::active`], `Active` at it, and `Pending` after;
/// [`Stepper::statuses`] overrides them per step. [`Stepper::show`] returns the clicked step index.
pub struct Stepper<'a> {
    id_label: &'a str,
    steps: &'a [&'a str],
    descriptions: &'a [&'a str],
    statuses: &'a [StepStatus],
    active: usize,
    vertical: bool,
    checkmarks: bool,
    clickable: bool,
    style: StepperStyle,
    enabled: bool,
}

impl<'a> Stepper<'a> {
    /// Creates a horizontal stepper over `steps` labels.
    pub fn new(id_label: &'a str, steps: &'a [&'a str]) -> Self {
        Self {
            id_label,
            steps,
            descriptions: &[],
            statuses: &[],
            active: 0,
            vertical: false,
            checkmarks: true,
            clickable: true,
            style: StepperStyle::default(),
            enabled: true,
        }
    }

    /// Sets the zero-based active step used to derive default statuses.
    pub fn active(mut self, index: usize) -> Self {
        self.active = index;
        self
    }

    /// Overrides per-step statuses; steps beyond the slice fall back to the derived status.
    pub fn statuses(mut self, statuses: &'a [StepStatus]) -> Self {
        self.statuses = statuses;
        self
    }

    /// Sets optional per-step description lines shown under each label.
    pub fn descriptions(mut self, descriptions: &'a [&'a str]) -> Self {
        self.descriptions = descriptions;
        self
    }

    /// Lays out steps vertically (`true`) or horizontally (`false`, default).
    pub fn vertical(mut self, vertical: bool) -> Self {
        self.vertical = vertical;
        self
    }

    /// Shows a checkmark in completed circles (`true`, default) or keeps the step number.
    pub fn checkmarks(mut self, checkmarks: bool) -> Self {
        self.checkmarks = checkmarks;
        self
    }

    /// Allows clicking completed steps to navigate back (`true` by default).
    pub fn clickable(mut self, clickable: bool) -> Self {
        self.clickable = clickable;
        self
    }

    /// Sets visual overrides.
    pub fn style(mut self, style: StepperStyle) -> Self {
        self.style = style;
        self
    }

    /// Sets whether completed steps are interactive.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    fn status(&self, i: usize) -> StepStatus {
        self.statuses
            .get(i)
            .copied()
            .unwrap_or(match i.cmp(&self.active) {
                core::cmp::Ordering::Less => StepStatus::Complete,
                core::cmp::Ordering::Equal => StepStatus::Active,
                core::cmp::Ordering::Greater => StepStatus::Pending,
            })
    }

    /// Emits the stepper and returns the index of a clicked completed step, if any.
    pub fn show(self, ui: &mut UiContext) -> Option<usize> {
        let id = ui.ids.id(self.id_label);
        let enabled = self.enabled && ui.is_scope_enabled();
        let theme = ui.theme;
        let st = &self.style;
        let circle = st.circle_size.unwrap_or(28.0);
        let complete_bg = st.complete_bg.unwrap_or(theme.primary);
        let conn_idle = st.connector_color.unwrap_or(theme.border);
        let conn_done = st.connector_complete_color.unwrap_or(complete_bg);
        let thick = st.connector_thickness.unwrap_or(2.0);
        let conn_len = st.connector_length.unwrap_or(24.0);
        let label_fg = st.label_fg.unwrap_or(theme.text_muted);
        let active_label_fg = st.active_label_fg.unwrap_or(theme.text);
        let desc_fg = st.description_fg.unwrap_or(theme.text_muted);
        let font_size = st.font_size.unwrap_or(theme.font_size);
        let desc_size = st.description_size.unwrap_or((font_size - 2.0).max(8.0));
        let hover_bg = st.hover_bg.unwrap_or(theme.surface_alt);
        let palette = |s: StepStatus| -> (Color, Color, Option<Color>) {
            match s {
                StepStatus::Pending => (
                    st.pending_bg.unwrap_or(theme.surface_alt),
                    st.pending_fg.unwrap_or(theme.text_muted),
                    Some(st.pending_fg.unwrap_or(theme.border)),
                ),
                StepStatus::Active => (
                    st.active_bg.unwrap_or(theme.primary),
                    st.active_fg.unwrap_or(theme.on_primary),
                    None,
                ),
                StepStatus::Complete => (
                    complete_bg,
                    st.complete_fg.unwrap_or(theme.on_primary),
                    None,
                ),
                StepStatus::Error => (
                    st.error_bg.unwrap_or(Color::from_hex(0xEF4444)),
                    st.error_fg.unwrap_or(Color::WHITE),
                    None,
                ),
            }
        };

        let n = self.steps.len();
        let statuses: Vec<StepStatus> = (0..n).map(|i| self.status(i)).collect();
        let step_ids: Vec<WidgetId> = (0..n)
            .map(|i| derive_id(ui, id, i as u64, "__step__"))
            .collect();
        let mut picked = None;
        for (i, &sid) in step_ids.iter().enumerate() {
            let can_click = self.clickable && enabled && statuses[i] == StepStatus::Complete;
            if can_click && take_activation(ui, sid) {
                picked = Some(i);
            }
        }

        let vertical = self.vertical;
        let checkmarks = self.checkmarks;
        let clickable = self.clickable;
        let steps = self.steps;
        let descriptions = self.descriptions;
        let axis = if vertical {
            AxisKind::Col
        } else {
            AxisKind::Row
        };

        let emit_circle = |ui: &mut UiContext, i: usize, status: StepStatus| {
            let (bg, fg, bd) = palette(status);
            let mut z = ui.zstack(|ui| match status {
                StepStatus::Complete if checkmarks => {
                    segments_leaf(
                        ui,
                        None,
                        "__step_mark__",
                        checkbox_mark_segments(fg),
                        circle,
                        true,
                    );
                }
                StepStatus::Error => {
                    segments_leaf(ui, None, "__step_mark__", cross_segments(fg), circle, true);
                }
                _ => {
                    ui.txt(&(i + 1).to_string())
                        .fg(fg)
                        .sz((circle * 0.45).max(9.0))
                        .semibold();
                }
            });
            z = z.w(circle).h(circle).bg(bg).circle().center();
            if let Some(c) = bd {
                z = z.bd(1.5, c);
            }
            let _ = z;
        };

        let mut builder = ui.container_with_id(axis, self.id_label, id, |ui| {
            for i in 0..n {
                let status = statuses[i];
                let sid = step_ids[i];
                let done = status == StepStatus::Complete;
                let can_click = clickable && enabled && done;
                let lbl_col = if matches!(status, StepStatus::Active | StepStatus::Complete) {
                    active_label_fg
                } else {
                    label_fg
                };
                let desc = descriptions.get(i).copied().filter(|d| !d.is_empty());
                let text_block = |ui: &mut UiContext| {
                    ui.col(|ui| {
                        let mut l = ui.txt(steps[i]).fg(lbl_col).sz(font_size);
                        if status == StepStatus::Active {
                            l = l.semibold();
                        }
                        let _ = l;
                        if let Some(d) = desc {
                            ui.txt(d).fg(desc_fg).sz(desc_size);
                        }
                    })
                    .gap(2.0);
                };
                let mut step = ui.container_with_id(AxisKind::Row, steps[i], sid, |ui| {
                    if vertical {
                        ui.col(|ui| {
                            emit_circle(ui, i, status);
                            if i + 1 < n {
                                ui.txt("").w(thick).h(conn_len).bg(if done {
                                    conn_done
                                } else {
                                    conn_idle
                                });
                            }
                        })
                        .gap(4.0)
                        .align_center();
                    } else {
                        emit_circle(ui, i, status);
                    }
                    text_block(ui);
                });
                let idx = step.node_idx;
                step.ui.nodes[idx].semantic_value = Some(String::from(status.as_str()));
                step = step.gap(8.0).p(4.0).r(theme.radius);
                step = if vertical {
                    step.align_start()
                } else {
                    step.align_center()
                };
                if can_click {
                    step.ui.nodes[idx].role = Role::Button;
                    step.ui.nodes[idx].focusable = true;
                    step.ui.nodes[idx].hit_testable = true;
                    let _ = step.ui.ids.register_interactive(sid);
                    step = step.hover_bg(hover_bg);
                }
                let _ = step;
                if !vertical && i + 1 < n {
                    ui.ids.push_u64(i as u64);
                    ui.txt("").h(thick).min_w(conn_len).grow(1.0).bg(if done {
                        conn_done
                    } else {
                        conn_idle
                    });
                    ui.ids.pop_id();
                }
            }
        });
        builder = if vertical {
            builder.gap(0.0)
        } else {
            builder.gap(4.0).align_center()
        };
        let _ = builder;
        picked
    }
}
// DatePicker / TimePicker
/// Visual overrides shared by [`DatePicker`] and [`TimePicker`]. `None` fields inherit from the active [`Theme`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DatePickerStyle {
    /// Trigger / time field background (defaults to `theme.surface_alt`).
    pub field_bg: Option<Color>,
    /// Trigger / time field text color (defaults to `theme.text`).
    pub field_fg: Option<Color>,
    /// Trigger / time field border `(width, color)` (defaults to `(1.0, theme.border)`).
    pub field_bd: Option<(f32, Color)>,
    /// Trigger / time field corner radius (defaults to `theme.radius`).
    pub field_radius: Option<f32>,
    /// Popover background (defaults to `theme.surface`).
    pub popover_bg: Option<Color>,
    /// Popover border `(width, color)` (defaults to `(1.0, theme.border)`).
    pub popover_bd: Option<(f32, Color)>,
    /// Popover corner radius (defaults to `theme.radius`).
    pub popover_radius: Option<f32>,
    /// Popover drop shadow `(blur, color)` (defaults to `(14.0, rgba(0, 0, 0, 130))`).
    pub popover_shadow: Option<(f32, Color)>,
    /// Month/year header and arrow color (defaults to `theme.text`).
    pub header_fg: Option<Color>,
    /// Weekday header color (defaults to `theme.text_muted`).
    pub weekday_fg: Option<Color>,
    /// Day cell text color (defaults to `theme.text`).
    pub day_fg: Option<Color>,
    /// Day cell and stepper button hover background (defaults to `theme.surface_alt`).
    pub hover_bg: Option<Color>,
    /// Selected day / active AM-PM background (defaults to `theme.primary`).
    pub selected_bg: Option<Color>,
    /// Selected day / active AM-PM text color (defaults to `theme.on_primary`).
    pub selected_fg: Option<Color>,
    /// Ring color marking today (defaults to `theme.primary`).
    pub today_ring: Option<Color>,
    /// Out-of-range day and disabled arrow color (defaults to `theme.text_muted`).
    pub disabled_fg: Option<Color>,
    /// Square day cell size (defaults to `32.0`).
    pub cell_size: Option<f32>,
    /// Day cell corner radius (defaults to `cell_size / 2`, a circle).
    pub cell_radius: Option<f32>,
    /// Font size (defaults to `theme.font_size`).
    pub font_size: Option<f32>,
}

impl DatePickerStyle {
    /// Creates an empty style inheriting every value from the active [`Theme`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Overrides the trigger / time field background.
    pub fn field_bg(mut self, color: Color) -> Self {
        self.field_bg = Some(color);
        self
    }

    /// Overrides the trigger / time field text color.
    pub fn field_fg(mut self, color: Color) -> Self {
        self.field_fg = Some(color);
        self
    }

    /// Overrides the trigger / time field border.
    pub fn field_bd(mut self, width: f32, color: Color) -> Self {
        self.field_bd = Some((width.max(0.0), color));
        self
    }

    /// Overrides the trigger / time field corner radius.
    pub fn field_radius(mut self, radius: f32) -> Self {
        self.field_radius = Some(radius.max(0.0));
        self
    }

    /// Overrides the popover background.
    pub fn popover_bg(mut self, color: Color) -> Self {
        self.popover_bg = Some(color);
        self
    }

    /// Overrides the popover border.
    pub fn popover_bd(mut self, width: f32, color: Color) -> Self {
        self.popover_bd = Some((width.max(0.0), color));
        self
    }

    /// Overrides the popover corner radius.
    pub fn popover_radius(mut self, radius: f32) -> Self {
        self.popover_radius = Some(radius.max(0.0));
        self
    }

    /// Overrides the popover drop shadow.
    pub fn popover_shadow(mut self, blur: f32, color: Color) -> Self {
        self.popover_shadow = Some((blur.max(0.0), color));
        self
    }

    /// Overrides the month/year header color.
    pub fn header_fg(mut self, color: Color) -> Self {
        self.header_fg = Some(color);
        self
    }

    /// Overrides the weekday header color.
    pub fn weekday_fg(mut self, color: Color) -> Self {
        self.weekday_fg = Some(color);
        self
    }

    /// Overrides the day cell text color.
    pub fn day_fg(mut self, color: Color) -> Self {
        self.day_fg = Some(color);
        self
    }

    /// Overrides the hover background.
    pub fn hover_bg(mut self, color: Color) -> Self {
        self.hover_bg = Some(color);
        self
    }

    /// Overrides selected day / active AM-PM colors.
    pub fn selected(mut self, bg: Color, fg: Color) -> Self {
        self.selected_bg = Some(bg);
        self.selected_fg = Some(fg);
        self
    }

    /// Overrides the today ring color.
    pub fn today_ring(mut self, color: Color) -> Self {
        self.today_ring = Some(color);
        self
    }

    /// Overrides the out-of-range / disabled color.
    pub fn disabled_fg(mut self, color: Color) -> Self {
        self.disabled_fg = Some(color);
        self
    }

    /// Overrides the square day cell size.
    pub fn cell_size(mut self, size: f32) -> Self {
        self.cell_size = Some(size.max(16.0));
        self
    }

    /// Overrides the day cell corner radius.
    pub fn cell_radius(mut self, radius: f32) -> Self {
        self.cell_radius = Some(radius.max(0.0));
        self
    }

    /// Overrides the font size.
    pub fn font_size(mut self, pt: f32) -> Self {
        self.font_size = Some(pt.max(1.0));
        self
    }
}

// The date popover uses the shared `open_picker_id` slot (one floating picker at a time) and keeps
// its keyboard cursor in the per-widget `combobox_highlight` scratch map keyed by the popover id.
fn dp_cursor(ui: &UiContext, key: WidgetId) -> Option<CalendarDate> {
    ui.combobox_highlight
        .get(&key)
        .and_then(|&p| CalendarDate::from_packed(p))
}

fn dp_set_cursor(ui: &mut UiContext, key: WidgetId, date: CalendarDate) {
    if let Some(p) = date.packed() {
        ui.combobox_highlight.insert(key, p);
        ui.touch_state(key);
    }
}

/// 6x7 month grid for `month_of`: each slot is `Some(date)` inside the month.
fn month_grid(month_of: CalendarDate, week_start: u8) -> [Option<CalendarDate>; 42] {
    let first = month_of.first_of_month();
    let lead = usize::from((first.weekday() + 7 - week_start % 7) % 7);
    let dim = usize::from(CalendarDate::days_in_month(first.year(), first.month()));
    let mut grid = [None; 42];
    for d in 0..dim {
        if let Some(slot) = grid.get_mut(lead + d) {
            *slot = Some(first.add_days(d as i64));
        }
    }
    grid
}

/// Configure-before-build date picker: a trigger showing the formatted date plus an anchored
/// popover with a `< Month Year >` header, a 7-column day grid, `min`/`max` clamping, an optional
/// Today shortcut, and arrow / `PageUp` / `PageDown` / `Home` / `End` keyboard navigation.
///
/// The system clock is never read: supply the current date via [`DatePicker::today`].
pub struct DatePicker<'a> {
    id_label: &'a str,
    value: &'a mut CalendarDate,
    min: Option<CalendarDate>,
    max: Option<CalendarDate>,
    today: Option<CalendarDate>,
    today_label: &'a str,
    week_start: u8,
    month_names: &'a [&'a str; 12],
    weekday_names: &'a [&'a str; 7],
    formatter: Option<fn(CalendarDate) -> String>,
    style: DatePickerStyle,
    enabled: bool,
}

impl<'a> DatePicker<'a> {
    /// Creates a date picker bound to `value`.
    pub fn new(id_label: &'a str, value: &'a mut CalendarDate) -> Self {
        Self {
            id_label,
            value,
            min: None,
            max: None,
            today: None,
            today_label: "Today",
            week_start: 0,
            month_names: &ENGLISH_MONTHS,
            weekday_names: &ENGLISH_WEEKDAYS,
            formatter: None,
            style: DatePickerStyle::default(),
            enabled: true,
        }
    }

    /// Sets the earliest selectable date (the bound value is clamped into range).
    pub fn min_date(mut self, date: CalendarDate) -> Self {
        self.min = Some(date);
        self
    }

    /// Sets the latest selectable date (the bound value is clamped into range).
    pub fn max_date(mut self, date: CalendarDate) -> Self {
        self.max = Some(date);
        self
    }

    /// Supplies the current date, enabling the today ring and the Today shortcut button.
    pub fn today(mut self, date: CalendarDate) -> Self {
        self.today = Some(date);
        self
    }

    /// Overrides the Today shortcut button label (default `"Today"`).
    pub fn today_label(mut self, label: &'a str) -> Self {
        self.today_label = label;
        self
    }

    /// Sets the first weekday column (`0` = Sunday, default; `1` = Monday).
    pub fn week_start(mut self, weekday: u8) -> Self {
        self.week_start = weekday % 7;
        self
    }

    /// Overrides month names used in the header (January first).
    pub fn month_names(mut self, names: &'a [&'a str; 12]) -> Self {
        self.month_names = names;
        self
    }

    /// Overrides weekday column headers (Sunday first, regardless of [`DatePicker::week_start`]).
    pub fn weekday_names(mut self, names: &'a [&'a str; 7]) -> Self {
        self.weekday_names = names;
        self
    }

    /// Sets a custom trigger text formatter (default ISO `YYYY-MM-DD`).
    pub fn format(mut self, f: fn(CalendarDate) -> String) -> Self {
        self.formatter = Some(f);
        self
    }

    /// Sets visual overrides.
    pub fn style(mut self, style: DatePickerStyle) -> Self {
        self.style = style;
        self
    }

    /// Sets whether the picker is interactive.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Emits the trigger (and popover when open) and returns the trigger [`StyleBuilder`] (with `.changed()`).
    pub fn show(self, ui: &mut UiContext) -> StyleBuilder<'_> {
        let id = ui.ids.id(self.id_label);
        let _ = ui.ids.register_interactive(id);
        let enabled = self.enabled && ui.is_scope_enabled();
        let disabled_prev = !enabled || ui.prev_disabled_ids.contains(&id);
        let (min, max) = (self.min, self.max);
        let mut changed = false;
        let clamped = self.value.clamp_range(min, max);
        if clamped != *self.value {
            *self.value = clamped;
            changed = true;
        }

        let pop_id = derive_id(ui, id, 0, "__date_popover__");
        let prev_id = derive_id(ui, id, 0, "__date_prev__");
        let next_id = derive_id(ui, id, 0, "__date_next__");
        let today_id = derive_id(ui, id, 0, "__date_today__");
        let cell_id = |ui: &mut UiContext, d: CalendarDate| {
            derive_id(ui, pop_id, d.packed().unwrap_or(0) as u64, "__date_day__")
        };

        if !disabled_prev && take_activation(ui, id) {
            if ui.open_picker_id == Some(id) {
                ui.open_picker_id = None;
            } else {
                ui.open_picker_id = Some(id);
                dp_set_cursor(ui, pop_id, *self.value);
            }
        }
        let mut open = ui.open_picker_id == Some(id);
        if open && (disabled_prev || ui.overlay_should_dismiss(pop_id)) {
            ui.open_picker_id = None;
            open = false;
        }

        let mut cursor = if open {
            dp_cursor(ui, pop_id)
                .unwrap_or(*self.value)
                .clamp_range(min, max)
        } else {
            *self.value
        };
        let week_start = self.week_start;

        if open {
            let mut pick: Option<CalendarDate> = None;
            let grid = month_grid(cursor, week_start);
            let mut focus_in_grid = false;
            for d in grid.iter().flatten() {
                let cid = cell_id(ui, *d);
                if d.in_range(min, max) && take_activation(ui, cid) {
                    pick = Some(*d);
                }
                focus_in_grid |= ui.focused_id == Some(cid);
            }
            let prev_ok = cursor.first_of_month().add_days(-1).in_range(min, None)
                && cursor.first_of_month() > CalendarDate::MIN;
            let next_ok = cursor.last_of_month().add_days(1).in_range(None, max)
                && cursor.last_of_month() < CalendarDate::MAX;
            if prev_ok && take_activation(ui, prev_id) {
                cursor = cursor.add_months(-1).clamp_range(min, max);
            }
            if next_ok && take_activation(ui, next_id) {
                cursor = cursor.add_months(1).clamp_range(min, max);
            }
            if let Some(t) = self.today {
                if t.in_range(min, max) && take_activation(ui, today_id) {
                    pick = Some(t);
                }
            }

            let focus_in_popover = ui
                .focused_id
                .is_some_and(|f| f == id || f == prev_id || f == next_id || f == today_id);
            if pick.is_none() && (focus_in_grid || focus_in_popover) {
                let target = match ui.last_key_pressed {
                    Some(Key::Left) => Some(cursor.add_days(-1)),
                    Some(Key::Right) => Some(cursor.add_days(1)),
                    Some(Key::Up) => Some(cursor.add_days(-7)),
                    Some(Key::Down) => Some(cursor.add_days(7)),
                    Some(Key::PageUp) => Some(cursor.add_months(-1)),
                    Some(Key::PageDown) => Some(cursor.add_months(1)),
                    Some(Key::Home) => Some(cursor.first_of_month()),
                    Some(Key::End) => Some(cursor.last_of_month()),
                    _ => None,
                };
                if let Some(t) = target {
                    cursor = t.clamp_range(min, max);
                    ui.focused_id = Some(cell_id(ui, cursor));
                    ui.focus_visible = true;
                }
            }

            if let Some(d) = pick {
                let d = d.clamp_range(min, max);
                if d != *self.value {
                    *self.value = d;
                    changed = true;
                }
                ui.open_picker_id = None;
                ui.focused_id = Some(id);
                open = false;
            } else {
                dp_set_cursor(ui, pop_id, cursor);
            }
        }

        let theme = ui.theme;
        let st = &self.style;
        let font_size = st.font_size.unwrap_or(theme.font_size);
        let field_bg = st.field_bg.unwrap_or(theme.surface_alt);
        let field_fg = st.field_fg.unwrap_or(theme.text);
        let (field_bd_w, field_bd_c) = st.field_bd.unwrap_or((1.0, theme.border));
        let field_radius = st.field_radius.unwrap_or(theme.radius);
        let hover_bg = st.hover_bg.unwrap_or(theme.surface_alt);
        let muted = st.disabled_fg.unwrap_or(theme.text_muted);
        let text = match self.formatter {
            Some(f) => f(*self.value),
            None => self.value.to_string(),
        };
        let chev = (font_size * 0.9).max(8.0);

        let mut trigger = ui.container_with_id(AxisKind::Row, self.id_label, id, |ui| {
            ui.txt(&text)
                .fg(if enabled { field_fg } else { muted })
                .sz(font_size);
            segments_leaf(
                ui,
                None,
                "__date_chevron__",
                chevron_segments(Chevron::Down, muted, chev),
                chev,
                true,
            );
        });
        let tidx = trigger.node_idx;
        {
            let node = &mut trigger.ui.nodes[tidx];
            node.role = Role::Button;
            node.semantic_value = Some(self.value.to_string());
            node.enabled = enabled;
            node.focusable = enabled;
            node.hit_testable = enabled;
        }
        trigger = trigger
            .px(10.0)
            .py(6.0)
            .gap(8.0)
            .align_center()
            .bg(field_bg)
            .bd(field_bd_w, field_bd_c)
            .r(field_radius);
        if enabled {
            trigger = trigger.hover_bg(shift_hover(field_bg, hover_bg));
        }
        let ui = trigger.ui;

        if open {
            let trig_rect = ui
                .prev_rects
                .get(&id)
                .copied()
                .unwrap_or(Rect::new(0.0, 0.0, 140.0, 30.0));
            ui.register_overlay(OverlayEntry {
                id: pop_id,
                kind: OverlayKind::Popup,
                bounds: ui.prev_rects.get(&pop_id).copied().unwrap_or(Rect::ZERO),
                trigger_rect: trig_rect,
                trap_focus: false,
                dismiss_on_outside_click: true,
                dismiss_on_escape: true,
            });

            let cell = st.cell_size.unwrap_or(32.0);
            let cell_radius = st.cell_radius.unwrap_or(cell * 0.5);
            let cell_gap = 2.0_f32;
            let pad = 10.0_f32;
            let header_fg = st.header_fg.unwrap_or(theme.text);
            let weekday_fg = st.weekday_fg.unwrap_or(theme.text_muted);
            let day_fg = st.day_fg.unwrap_or(theme.text);
            let sel_bg = st.selected_bg.unwrap_or(theme.primary);
            let sel_fg = st.selected_fg.unwrap_or(theme.on_primary);
            let today_ring = st.today_ring.unwrap_or(theme.primary);
            let pop_bg = st.popover_bg.unwrap_or(theme.surface);
            let (pop_bd_w, pop_bd_c) = st.popover_bd.unwrap_or((1.0, theme.border));
            let pop_radius = st.popover_radius.unwrap_or(theme.radius);
            let (shadow_blur, shadow_col) = st
                .popover_shadow
                .unwrap_or((14.0, Color::rgba(0, 0, 0, 130)));
            let grid_w = cell * 7.0 + cell_gap * 6.0;
            let pop_w = grid_w + pad * 2.0;
            let has_today = self.today.is_some();
            let est_h = pad * 2.0
                + 28.0
                + 20.0
                + (cell + cell_gap) * 6.0
                + if has_today { cell + 8.0 } else { 0.0 }
                + 24.0;
            let pop_y =
                if trig_rect.y + trig_rect.h + est_h > ui.viewport_h && trig_rect.y > est_h + 4.0 {
                    (trig_rect.y - est_h - 4.0).max(4.0)
                } else {
                    trig_rect.y + trig_rect.h + 4.0
                };

            let prev_ok = cursor.first_of_month().add_days(-1).in_range(min, None)
                && cursor.first_of_month() > CalendarDate::MIN;
            let next_ok = cursor.last_of_month().add_days(1).in_range(None, max)
                && cursor.last_of_month() < CalendarDate::MAX;
            let title = format!(
                "{} {}",
                self.month_names[usize::from(cursor.month() - 1)],
                cursor.year()
            );
            let grid = month_grid(cursor, week_start);
            let cells: Vec<Option<(CalendarDate, WidgetId)>> = grid
                .iter()
                .map(|d| d.map(|d| (d, cell_id(ui, d))))
                .collect();
            let value = *self.value;
            let today = self.today;
            let today_label = self.today_label;
            let weekday_names = self.weekday_names;
            let nav = cell.min(28.0);

            let nav_btn =
                |ui: &mut UiContext, nid: WidgetId, label: &str, dir: Chevron, ok: bool| {
                    let mut b = segments_leaf(
                        ui,
                        Some(nid),
                        label,
                        chevron_segments(dir, if ok { header_fg } else { muted }, nav),
                        nav,
                        ok,
                    )
                    .r(nav * 0.5);
                    if ok {
                        b = b.hover_bg(hover_bg);
                    }
                    let _ = b;
                };

            let mut pop = ui.build_container_overlay_with_id("__date_popover__", pop_id, |ui| {
                ui.row(|ui| {
                    nav_btn(ui, prev_id, "Previous month", Chevron::Left, prev_ok);
                    ui.txt(&title)
                        .fg(header_fg)
                        .sz(font_size)
                        .semibold()
                        .grow(1.0)
                        .align(TextAlign::Center);
                    nav_btn(ui, next_id, "Next month", Chevron::Right, next_ok);
                })
                .w(grid_w)
                .gap(4.0)
                .align_center();

                ui.row(|ui| {
                    for k in 0..7usize {
                        let wd = (k + usize::from(week_start)) % 7;
                        ui.txt(weekday_names[wd])
                            .w(cell)
                            .fg(weekday_fg)
                            .sz((font_size - 2.0).max(8.0))
                            .align(TextAlign::Center);
                    }
                })
                .gap(cell_gap);

                for week in cells.chunks(7) {
                    ui.row(|ui| {
                        for slot in week {
                            match *slot {
                                Some((d, cid)) => {
                                    let ok = d.in_range(min, max);
                                    let selected = d == value;
                                    let is_today = today == Some(d);
                                    let mut b = id_button(ui, cid, &d.day().to_string(), ok)
                                        .w(cell)
                                        .h(cell)
                                        .sz(font_size)
                                        .r(cell_radius);
                                    b = if selected {
                                        b.bg(sel_bg).fg(sel_fg).semibold()
                                    } else {
                                        b.fg(if ok { day_fg } else { muted })
                                    };
                                    if ok && !selected {
                                        b = b.hover_bg(hover_bg);
                                    }
                                    if is_today && !selected {
                                        b = b.bd(1.0, today_ring);
                                    }
                                    let _ = b;
                                }
                                None => {
                                    ui.txt("").w(cell).h(cell);
                                }
                            }
                        }
                    })
                    .gap(cell_gap);
                }

                if let Some(t) = today {
                    let ok = t.in_range(min, max);
                    let mut b = id_button(ui, today_id, today_label, ok)
                        .w(grid_w)
                        .h(cell)
                        .sz(font_size)
                        .r(field_radius)
                        .fg(if ok { header_fg } else { muted })
                        .bg(field_bg);
                    if ok {
                        b = b.hover_bg(hover_bg);
                    }
                    let _ = b;
                }
            });
            pop = pop
                .pos(trig_rect.x, pop_y)
                .clamp_viewport()
                .w(pop_w)
                .p(pad)
                .gap(6.0)
                .bg(pop_bg)
                .r(pop_radius);
            if pop_bd_w > 0.0 {
                pop = pop.bd(pop_bd_w, pop_bd_c);
            }
            if shadow_blur > 0.0 {
                pop = pop.shadow(shadow_blur, shadow_col);
            }
            let _ = pop;
        }

        StyleBuilder {
            ui,
            node_idx: tidx,
            changed: changed && enabled,
        }
    }
}

// Hover tint for field-like triggers: use the style hover color unless it equals the idle fill.
fn shift_hover(idle: Color, hover: Color) -> Color {
    if idle == hover {
        crate::ui::context::shift_color_luminance(idle, 12)
    } else {
        hover
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TimeField {
    Hour,
    Minute,
    Second,
}

/// Configure-before-build time picker with hour/minute/(optional second) steppers,
/// 12-hour mode with an AM/PM toggle, and `Up`/`Down` keys on the focused field.
///
/// Fields wrap independently (minutes do not carry into hours).
pub struct TimePicker<'a> {
    id_label: &'a str,
    value: &'a mut TimeOfDay,
    seconds: bool,
    twelve_hour: bool,
    minute_step: u8,
    am_pm: [&'a str; 2],
    style: DatePickerStyle,
    enabled: bool,
}

impl<'a> TimePicker<'a> {
    /// Creates a 24-hour `HH:MM` time picker bound to `value`.
    pub fn new(id_label: &'a str, value: &'a mut TimeOfDay) -> Self {
        Self {
            id_label,
            value,
            seconds: false,
            twelve_hour: false,
            minute_step: 1,
            am_pm: ["AM", "PM"],
            style: DatePickerStyle::default(),
            enabled: true,
        }
    }

    /// Shows a seconds field.
    pub fn seconds(mut self, show: bool) -> Self {
        self.seconds = show;
        self
    }

    /// Uses a 12-hour clock with an AM/PM toggle (`false`, 24-hour, by default).
    pub fn twelve_hour(mut self, twelve: bool) -> Self {
        self.twelve_hour = twelve;
        self
    }

    /// Sets the minute increment for steppers and keys (`1..=30`, default `1`).
    pub fn minute_step(mut self, step: u8) -> Self {
        self.minute_step = step.clamp(1, 30);
        self
    }

    /// Overrides the AM/PM toggle labels.
    pub fn am_pm_labels(mut self, am: &'a str, pm: &'a str) -> Self {
        self.am_pm = [am, pm];
        self
    }

    /// Sets visual overrides (field, hover, and selected colors are used).
    pub fn style(mut self, style: DatePickerStyle) -> Self {
        self.style = style;
        self
    }

    /// Sets whether the picker is interactive.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    fn step_field(v: TimeOfDay, field: TimeField, dir: i64, minute_step: u8) -> TimeOfDay {
        let wrap = |cur: u8, delta: i64, modulus: i64| -> u8 {
            (i64::from(cur) + delta).rem_euclid(modulus) as u8
        };
        let (mut h, mut m, mut s) = (v.hour(), v.minute(), v.second());
        match field {
            TimeField::Hour => h = wrap(h, dir, 24),
            TimeField::Minute => {
                let step = i64::from(minute_step.max(1));
                let snapped = (i64::from(m) / step) * step;
                m = if snapped != i64::from(m) && dir > 0 {
                    wrap(snapped as u8, step, 60)
                } else if snapped != i64::from(m) {
                    snapped as u8
                } else {
                    wrap(m, dir * step, 60)
                };
            }
            TimeField::Second => s = wrap(s, dir, 60),
        }
        TimeOfDay::new(h, m, s).unwrap_or(v)
    }

    /// Emits the time picker and returns its [`StyleBuilder`] (with `.changed()`).
    pub fn show(self, ui: &mut UiContext) -> StyleBuilder<'_> {
        let id = ui.ids.id(self.id_label);
        let enabled = self.enabled && ui.is_scope_enabled();
        let disabled_prev = !enabled || ui.prev_disabled_ids.contains(&id);
        let mut fields = vec![TimeField::Hour, TimeField::Minute];
        if self.seconds {
            fields.push(TimeField::Second);
        }
        let ids: Vec<[WidgetId; 3]> = fields
            .iter()
            .enumerate()
            .map(|(k, _)| {
                let k = k as u64;
                [
                    derive_id(ui, id, k, "__time_up__"),
                    derive_id(ui, id, k, "__time_value__"),
                    derive_id(ui, id, k, "__time_down__"),
                ]
            })
            .collect();
        let ampm_id = derive_id(ui, id, 0, "__time_ampm__");

        let start = *self.value;
        let mut v = start;
        if !disabled_prev {
            for (field, [up, val, down]) in fields.iter().zip(&ids) {
                if take_activation(ui, *up) {
                    v = Self::step_field(v, *field, 1, self.minute_step);
                }
                if take_activation(ui, *down) {
                    v = Self::step_field(v, *field, -1, self.minute_step);
                }
                let focused = ui.focused_id.is_some()
                    && (ui.focused_id == Some(*val)
                        || ui.focused_id == Some(*up)
                        || ui.focused_id == Some(*down));
                if focused {
                    match ui.last_key_pressed {
                        Some(Key::Up) => v = Self::step_field(v, *field, 1, self.minute_step),
                        Some(Key::Down) => v = Self::step_field(v, *field, -1, self.minute_step),
                        _ => {}
                    }
                }
            }
            if self.twelve_hour && take_activation(ui, ampm_id) {
                v = v.add_seconds(if v.hour() >= 12 { -43_200 } else { 43_200 });
            }
        }
        let changed = v != start;
        *self.value = v;

        let theme = ui.theme;
        let st = &self.style;
        let font_size = st.font_size.unwrap_or(theme.font_size);
        let field_bg = st.field_bg.unwrap_or(theme.surface_alt);
        let field_fg = st.field_fg.unwrap_or(theme.text);
        let (bd_w, bd_c) = st.field_bd.unwrap_or((1.0, theme.border));
        let radius = st.field_radius.unwrap_or(theme.radius);
        let hover_bg = shift_hover(field_bg, st.hover_bg.unwrap_or(theme.surface_alt));
        let sel_bg = st.selected_bg.unwrap_or(theme.primary);
        let sel_fg = st.selected_fg.unwrap_or(theme.on_primary);
        let muted = st.disabled_fg.unwrap_or(theme.text_muted);
        let fg = if enabled { field_fg } else { muted };
        let arrow = (font_size + 2.0).max(12.0);
        let value_w = font_size * 1.6 + 8.0;
        let (h12, pm) = v.hour12();
        let twelve = self.twelve_hour;
        let am_pm = self.am_pm;
        let text_for = |f: TimeField| -> String {
            match f {
                TimeField::Hour if twelve => format!("{h12:02}"),
                TimeField::Hour => format!("{:02}", v.hour()),
                TimeField::Minute => format!("{:02}", v.minute()),
                TimeField::Second => format!("{:02}", v.second()),
            }
        };

        let mut b = ui.container_with_id(AxisKind::Row, self.id_label, id, |ui| {
            for (k, (field, [up, val, down])) in fields.iter().zip(&ids).enumerate() {
                ui.ids.push_u64(k as u64);
                if k > 0 {
                    ui.txt(":").fg(fg).sz(font_size).semibold();
                }
                ui.col(|ui| {
                    let mut u = segments_leaf(
                        ui,
                        Some(*up),
                        "Increment",
                        chevron_segments(Chevron::Up, fg, arrow),
                        arrow,
                        enabled,
                    )
                    .r(4.0);
                    if enabled {
                        u = u.hover_bg(hover_bg);
                    }
                    let _ = u;
                    id_button(ui, *val, &text_for(*field), enabled)
                        .w(value_w)
                        .sz(font_size)
                        .fg(fg)
                        .mono()
                        .px(2.0)
                        .py(2.0)
                        .r(4.0);
                    let mut d = segments_leaf(
                        ui,
                        Some(*down),
                        "Decrement",
                        chevron_segments(Chevron::Down, fg, arrow),
                        arrow,
                        enabled,
                    )
                    .r(4.0);
                    if enabled {
                        d = d.hover_bg(hover_bg);
                    }
                    let _ = d;
                })
                .align_center()
                .gap(0.0);
                ui.ids.pop_id();
            }
            if twelve {
                let mut t = id_button(ui, ampm_id, am_pm[usize::from(pm)], enabled)
                    .sz(font_size)
                    .px(8.0)
                    .py(4.0)
                    .r(radius)
                    .bg(if enabled { sel_bg } else { field_bg })
                    .fg(if enabled { sel_fg } else { muted });
                if enabled {
                    t = t.semibold();
                }
                let _ = t;
            }
        });
        let idx = b.node_idx;
        b.ui.nodes[idx].semantic_value = Some(v.to_string());
        b = b
            .gap(4.0)
            .p(4.0)
            .align_center()
            .bg(field_bg)
            .bd(bd_w, bd_c)
            .r(radius);
        if !enabled {
            b = b.enabled(false);
        }
        b.changed = changed && enabled;
        b
    }
}

impl Widget for Breadcrumb<'_> {
    type Response<'u> = Option<usize>;
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        Breadcrumb::show(self, ui)
    }
}

impl Widget for Pagination<'_> {
    type Response<'u> = StyleBuilder<'u>;
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        Pagination::show(self, ui)
    }
}

impl Widget for Stepper<'_> {
    type Response<'u> = Option<usize>;
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        Stepper::show(self, ui)
    }
}

impl Widget for DatePicker<'_> {
    type Response<'u> = StyleBuilder<'u>;
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        DatePicker::show(self, ui)
    }
}

impl Widget for TimePicker<'_> {
    type Response<'u> = StyleBuilder<'u>;
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        TimePicker::show(self, ui)
    }
}

impl UiContext {
    /// Shorthand for [`Breadcrumb::new`]; returns the clicked segment index.
    pub fn breadcrumb(&mut self, id_label: &str, segments: &[&str]) -> Option<usize> {
        Breadcrumb::new(id_label, segments).show(self)
    }

    /// Shorthand for [`Pagination::new`] over a zero-based `current` page.
    pub fn pagination(
        &mut self,
        id_label: &str,
        current: &mut usize,
        total_pages: usize,
    ) -> StyleBuilder<'_> {
        Pagination::new(id_label, current, total_pages).show(self)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        breadcrumb_slots, pagination_items, Breadcrumb, CalendarDate, DatePicker, PageItem,
        Pagination, StepStatus, Stepper, TimeOfDay, TimePicker,
    };
    use crate::ui::context::UiContext;
    use crate::ui::types::{Key, Modifiers, PointerButton, Rect};

    fn date(y: i32, m: u8, d: u8) -> CalendarDate {
        CalendarDate::new(y, m, d).expect("valid date")
    }

    fn find(ui: &UiContext, label: &str) -> Rect {
        ui.semantics()
            .iter()
            .find(|n| n.label == label)
            .unwrap_or_else(|| panic!("semantic node {label:?}"))
            .bounds
    }

    fn click(ui: &mut UiContext, r: Rect) {
        ui.on_pointer_move(r.x + r.w * 0.5, r.y + r.h * 0.5);
        ui.on_pointer_down(PointerButton::Left);
        ui.on_pointer_up(PointerButton::Left);
    }

    #[test]
    fn leap_years_and_month_lengths() {
        assert!(!CalendarDate::is_leap_year(1970));
        assert!(CalendarDate::is_leap_year(2000));
        assert!(CalendarDate::is_leap_year(2024));
        assert!(!CalendarDate::is_leap_year(2100));
        assert!(CalendarDate::new(2000, 2, 29).is_some());
        assert!(CalendarDate::new(2100, 2, 29).is_none());
        assert!(CalendarDate::new(2023, 2, 29).is_none());
        assert_eq!(CalendarDate::days_in_month(2024, 2), 29);
        assert_eq!(CalendarDate::days_in_month(2100, 2), 28);
        assert_eq!(CalendarDate::days_in_month(2024, 4), 30);
        assert_eq!(CalendarDate::days_in_month(2024, 13), 0);
    }

    #[test]
    fn day_of_week_and_epoch_round_trip() {
        assert_eq!(
            CalendarDate::UNIX_EPOCH.weekday(),
            4,
            "1970-01-01 is a Thursday"
        );
        assert_eq!(CalendarDate::UNIX_EPOCH.days_since_epoch(), 0);
        assert_eq!(date(2000, 2, 29).weekday(), 2, "2000-02-29 is a Tuesday");
        assert_eq!(date(2024, 1, 1).weekday(), 1, "2024-01-01 is a Monday");
        assert_eq!(date(2100, 3, 1).weekday(), 1, "2100-03-01 is a Monday");
        assert_eq!(date(1, 1, 1).weekday(), 1, "0001-01-01 is a Monday");
        for d in [
            date(1, 1, 1),
            date(1600, 2, 29),
            date(2024, 12, 31),
            date(9999, 12, 31),
        ] {
            assert_eq!(CalendarDate::from_days_since_epoch(d.days_since_epoch()), d);
            let wd_from_days = (d.days_since_epoch() + 4).rem_euclid(7) as u8;
            assert_eq!(d.weekday(), wd_from_days, "{d}");
        }
        assert_eq!(
            CalendarDate::from_unix_seconds(951_782_400),
            date(2000, 2, 29)
        );
        assert_eq!(date(2024, 2, 28).add_days(1), date(2024, 2, 29));
        assert_eq!(date(2023, 12, 31).add_days(1), date(2024, 1, 1));
        assert_eq!(date(2024, 1, 31).add_months(1), date(2024, 2, 29));
        assert_eq!(date(2024, 3, 31).add_months(-13), date(2023, 2, 28));
        assert_eq!(date(9999, 12, 1).add_months(5), CalendarDate::MAX);
        assert!(date(2024, 1, 1) < date(2024, 1, 2) && date(2023, 12, 31) < date(2024, 1, 1));
        assert_eq!(date(2024, 3, 5).to_string(), "2024-03-05");
        assert_eq!(
            TimeOfDay::new(0, 30, 0).map(TimeOfDay::hour12),
            Some((12, false))
        );
        assert_eq!(
            TimeOfDay::new(23, 59, 59).map(|t| t.add_seconds(1)),
            Some(TimeOfDay::MIDNIGHT)
        );
    }

    #[test]
    fn date_min_max_clamping() {
        let lo = date(2024, 3, 10);
        let hi = date(2024, 3, 20);
        assert_eq!(date(2024, 1, 1).clamp_range(Some(lo), Some(hi)), lo);
        assert_eq!(date(2025, 1, 1).clamp_range(Some(lo), Some(hi)), hi);
        assert_eq!(
            date(2024, 3, 15).clamp_range(Some(lo), Some(hi)),
            date(2024, 3, 15)
        );
        assert_eq!(
            date(2024, 3, 25).clamp_range(Some(hi), Some(lo)),
            hi,
            "min wins when inverted"
        );
        assert!(!date(2024, 3, 9).in_range(Some(lo), Some(hi)));

        let mut ui = UiContext::new();
        let mut value = date(2023, 6, 1);
        ui.begin_frame(500.0, 500.0, 1.0);
        let changed = ui
            .add(DatePicker::new("dp", &mut value).min_date(lo).max_date(hi))
            .changed();
        ui.end_frame();
        assert!(changed);
        assert_eq!(value, lo);
    }

    #[test]
    fn date_picker_opens_selects_and_navigates() {
        let mut ui = UiContext::new();
        let mut value = date(2024, 3, 15);
        let lo = date(2024, 3, 5);
        let run = |ui: &mut UiContext, v: &mut CalendarDate| -> bool {
            ui.begin_frame(600.0, 600.0, 1.0);
            let c = ui
                .add(
                    DatePicker::new("when", v)
                        .min_date(lo)
                        .today(date(2024, 3, 20)),
                )
                .changed();
            ui.end_frame();
            c
        };
        run(&mut ui, &mut value);
        let trig = ui.prev_rect_by_label("when").expect("trigger rect");
        click(&mut ui, trig);
        run(&mut ui, &mut value);
        run(&mut ui, &mut value);
        assert!(ui
            .semantics()
            .iter()
            .any(|n| n.label == "March 2024" && n.is_overlay));

        // Out-of-range day 3 is disabled and does not select.
        {
            let r = find(&ui, "3");
            click(&mut ui, r);
        }
        assert!(!run(&mut ui, &mut value));
        assert_eq!(value, date(2024, 3, 15));

        {
            let r = find(&ui, "22");
            click(&mut ui, r);
        }
        assert!(run(&mut ui, &mut value));
        assert_eq!(value, date(2024, 3, 22));
        run(&mut ui, &mut value);
        assert!(!ui.semantics().iter().any(|n| n.label == "March 2024"));

        // Reopen, page to April via the next arrow, then use keyboard Right + Enter.
        let trig = ui.prev_rect_by_label("when").expect("trigger rect");
        click(&mut ui, trig);
        run(&mut ui, &mut value);
        run(&mut ui, &mut value);
        {
            let r = find(&ui, "Next month");
            click(&mut ui, r);
        }
        run(&mut ui, &mut value);
        assert!(ui.semantics().iter().any(|n| n.label == "April 2024"));
        ui.on_key_down(Key::Right, Modifiers::default());
        run(&mut ui, &mut value);
        ui.on_key_down(Key::Enter, Modifiers::default());
        assert!(run(&mut ui, &mut value));
        assert_eq!(value, date(2024, 4, 23));

        // Today shortcut.
        let trig = ui.prev_rect_by_label("when").expect("trigger rect");
        click(&mut ui, trig);
        run(&mut ui, &mut value);
        run(&mut ui, &mut value);
        {
            let r = find(&ui, "Today");
            click(&mut ui, r);
        }
        assert!(run(&mut ui, &mut value));
        assert_eq!(value, date(2024, 3, 20));
    }

    #[test]
    fn pagination_ellipsis_page_list() {
        use PageItem::{Ellipsis as E, Page as P};
        assert_eq!(pagination_items(0, 0, 1), vec![]);
        assert_eq!(pagination_items(2, 5, 1), (0..5).map(P).collect::<Vec<_>>());
        assert_eq!(
            pagination_items(0, 20, 1),
            vec![P(0), P(1), P(2), P(3), P(4), E, P(19)]
        );
        assert_eq!(
            pagination_items(3, 20, 1),
            vec![P(0), P(1), P(2), P(3), P(4), E, P(19)]
        );
        assert_eq!(
            pagination_items(4, 20, 1),
            vec![P(0), E, P(3), P(4), P(5), E, P(19)]
        );
        assert_eq!(
            pagination_items(10, 20, 1),
            vec![P(0), E, P(9), P(10), P(11), E, P(19)]
        );
        assert_eq!(
            pagination_items(19, 20, 1),
            vec![P(0), E, P(15), P(16), P(17), P(18), P(19)]
        );
        assert_eq!(
            pagination_items(50, 100, 2),
            vec![P(0), E, P(48), P(49), P(50), P(51), P(52), E, P(99)]
        );
        for cur in 0..40 {
            assert_eq!(
                pagination_items(cur, 40, 1).len(),
                7,
                "constant width at {cur}"
            );
        }
    }

    #[test]
    fn pagination_click_and_keyboard() {
        let mut ui = UiContext::new();
        let mut page = 0usize;
        let run = |ui: &mut UiContext, p: &mut usize| -> bool {
            ui.begin_frame(600.0, 200.0, 1.0);
            let c = ui.add(Pagination::new("pager", p, 20)).changed();
            ui.end_frame();
            c
        };
        run(&mut ui, &mut page);
        {
            let r = find(&ui, "5");
            click(&mut ui, r);
        }
        assert!(run(&mut ui, &mut page));
        assert_eq!(page, 4);
        ui.on_key_down(Key::Right, Modifiers::default());
        assert!(run(&mut ui, &mut page));
        assert_eq!(page, 5);
        ui.on_key_down(Key::End, Modifiers::default());
        run(&mut ui, &mut page);
        assert_eq!(page, 19);
        {
            let r = find(&ui, "Previous page");
            click(&mut ui, r);
        }
        run(&mut ui, &mut page);
        assert_eq!(page, 18);
    }

    #[test]
    fn breadcrumb_collapse_and_click_index() {
        assert_eq!(breadcrumb_slots(3, None), vec![Some(0), Some(1), Some(2)]);
        assert_eq!(
            breadcrumb_slots(6, Some(3)),
            vec![Some(0), None, Some(4), Some(5)]
        );
        assert_eq!(
            breadcrumb_slots(3, Some(3)),
            vec![Some(0), Some(1), Some(2)]
        );

        let segs = ["Home", "Docs", "Guides", "Widgets", "Breadcrumb"];
        let mut ui = UiContext::new();
        let run = |ui: &mut UiContext| -> Option<usize> {
            ui.begin_frame(800.0, 200.0, 1.0);
            let r = ui.add(Breadcrumb::new("crumbs", &segs).max_visible(3));
            let s = ui.add(Breadcrumb::new("plain", &["Root", "Leaf"]).separator("/"));
            ui.end_frame();
            r.or(s.map(|i| i + 100))
        };
        assert_eq!(run(&mut ui), None);
        assert!(ui.semantics().iter().any(|n| n.label == "..."));
        assert!(!ui.semantics().iter().any(|n| n.label == "Docs"));
        {
            let r = find(&ui, "Widgets");
            click(&mut ui, r);
        }
        assert_eq!(run(&mut ui), Some(3));
        {
            let r = find(&ui, "Home");
            click(&mut ui, r);
        }
        assert_eq!(run(&mut ui), Some(0));
        // The current (last) segment is not clickable.
        {
            let r = find(&ui, "Breadcrumb");
            click(&mut ui, r);
        }
        assert_eq!(run(&mut ui), None);
        {
            let r = find(&ui, "Root");
            click(&mut ui, r);
        }
        assert_eq!(run(&mut ui), Some(100));
    }

    #[test]
    fn stepper_click_completed_steps_only() {
        let steps = ["Account", "Profile", "Billing", "Review"];
        let statuses = [StepStatus::Complete, StepStatus::Error, StepStatus::Active];
        for vertical in [false, true] {
            let mut ui = UiContext::new();
            let run = |ui: &mut UiContext| -> Option<usize> {
                ui.begin_frame(800.0, 600.0, 1.0);
                let r = ui.add(
                    Stepper::new("wizard", &steps)
                        .active(2)
                        .statuses(&statuses)
                        .descriptions(&["Sign in", "", "Card"])
                        .vertical(vertical),
                );
                ui.end_frame();
                r
            };
            assert_eq!(run(&mut ui), None);
            let sem = |ui: &UiContext, l: &str| {
                ui.semantics()
                    .iter()
                    .find(|n| n.label == l && n.value.is_some())
                    .map(|n| n.value.clone())
            };
            assert_eq!(sem(&ui, "Profile"), Some(Some(String::from("error"))));
            assert_eq!(sem(&ui, "Review"), Some(Some(String::from("pending"))));
            {
                let r = find(&ui, "Account");
                click(&mut ui, r);
            }
            assert_eq!(run(&mut ui), Some(0), "vertical={vertical}");
            {
                let r = find(&ui, "Billing");
                click(&mut ui, r);
            }
            assert_eq!(run(&mut ui), None, "active step is not clickable");
            {
                let r = find(&ui, "Review");
                click(&mut ui, r);
            }
            assert_eq!(run(&mut ui), None, "pending step is not clickable");
        }
    }

    #[test]
    fn time_picker_steppers_keys_and_am_pm() {
        let mut ui = UiContext::new();
        let mut t = TimeOfDay::new(9, 58, 0).expect("valid time");
        let run = |ui: &mut UiContext, t: &mut TimeOfDay| -> bool {
            ui.begin_frame(500.0, 300.0, 1.0);
            let c = ui
                .add(TimePicker::new("alarm", t).twelve_hour(true).minute_step(5))
                .changed();
            ui.end_frame();
            c
        };
        run(&mut ui, &mut t);
        // Minute "58" snaps up to the next 5-minute step and wraps to 00 without carrying.
        let incs: Vec<Rect> = ui
            .semantics()
            .iter()
            .filter(|n| n.label == "Increment")
            .map(|n| n.bounds)
            .collect();
        assert_eq!(incs.len(), 2);
        click(&mut ui, incs[1]);
        assert!(run(&mut ui, &mut t));
        assert_eq!((t.hour(), t.minute()), (9, 0));

        // Focus the hour field and press Up/Down.
        {
            let r = find(&ui, "09");
            click(&mut ui, r);
        }
        run(&mut ui, &mut t);
        ui.on_key_down(Key::Up, Modifiers::default());
        assert!(run(&mut ui, &mut t));
        assert_eq!(t.hour(), 10);

        {
            let r = find(&ui, "AM");
            click(&mut ui, r);
        }
        assert!(run(&mut ui, &mut t));
        assert_eq!(t.hour(), 22);
        assert!(ui.semantics().iter().any(|n| n.label == "PM"));
    }
}
