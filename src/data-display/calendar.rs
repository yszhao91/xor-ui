//! Calendar data display component.

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::theme::{TextAlign, TextBaseline, current_theme};
use crate::core::{KeyCode, Point, PointerPhase, Rect, SemanticIcon, UIRenderContext, UiEvent};
use crate::impl_component_layout_props;
use serde::{Deserialize, Serialize};

const DEFAULT_WIDTH: f32 = 360.0;
const DEFAULT_HEIGHT: f32 = 330.0;
const COMPACT_WIDTH: f32 = 320.0;
const COMPACT_HEIGHT: f32 = 300.0;
const HEADER_HEIGHT: f32 = 48.0;
const WEEKDAY_HEIGHT: f32 = 26.0;
const OUTER_PADDING: f32 = 12.0;
const CONTROL_SIZE: f32 = 28.0;
const CONTROL_GAP: f32 = 6.0;
const YEAR_CELL_GAP: f32 = 8.0;

#[derive(Debug, Clone)]
pub struct CalendarConfig {
    pub mode: CalendarMode,
    pub full_screen: bool,
}

impl Default for CalendarConfig {
    fn default() -> Self {
        Self {
            mode: CalendarMode::Month,
            full_screen: true,
        }
    }
}

impl CalendarConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn mode(mut self, mode: CalendarMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn full_screen(mut self, full_screen: bool) -> Self {
        self.full_screen = full_screen;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CalendarMode {
    Month,
    Year,
}

#[derive(Debug, Clone)]
pub struct Calendar {
    pub config: CalendarConfig,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
    pub view_year: i32,
    pub view_month: u8,
    pub today: CalendarDate,
    selected_date: Option<CalendarDate>,
    hovered_date: Option<CalendarDate>,
    clicked_date: Option<CalendarDate>,
    hovered_month: Option<u8>,
    clicked_month: Option<u8>,
    hovered_control: Option<CalendarControl>,
}

impl Default for Calendar {
    fn default() -> Self {
        Self::new(CalendarConfig::default())
    }
}

impl Calendar {
    pub fn new(config: CalendarConfig) -> Self {
        let size = if config.full_screen {
            (DEFAULT_WIDTH, DEFAULT_HEIGHT)
        } else {
            (COMPACT_WIDTH, COMPACT_HEIGHT)
        };
        Self {
            config,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size,
            view_year: 2026,
            view_month: 1,
            today: CalendarDate::new(2026, 1, 1),
            selected_date: None,
            hovered_date: None,
            clicked_date: None,
            hovered_month: None,
            clicked_month: None,
            hovered_control: None,
        }
    }

    pub fn month(year: i32, month: u8) -> Self {
        Self::new(CalendarConfig::default()).view_month(year, month)
    }

    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.set_position(x, y);
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width.max(240.0), height.max(240.0));
        self
    }

    pub fn view_month(mut self, year: i32, month: u8) -> Self {
        self.view_year = year;
        self.view_month = month.clamp(1, 12);
        self
    }

    pub fn today(mut self, today: CalendarDate) -> Self {
        self.today = CalendarDate::clamped(today.year, today.month, today.day);
        self
    }

    pub fn selected(mut self, selected: CalendarDate) -> Self {
        let selected = CalendarDate::clamped(selected.year, selected.month, selected.day);
        self.view_year = selected.year;
        self.view_month = selected.month;
        self.selected_date = Some(selected);
        self
    }

    pub fn mode(mut self, mode: CalendarMode) -> Self {
        self.config.mode = mode;
        self
    }

    pub fn selected_date(&self) -> Option<CalendarDate> {
        self.selected_date
    }

    pub fn hovered_date(&self) -> Option<CalendarDate> {
        self.hovered_date
    }

    pub fn clicked_date(&self) -> Option<CalendarDate> {
        self.clicked_date
    }

    pub fn take_clicked_date(&mut self) -> Option<CalendarDate> {
        self.clicked_date.take()
    }

    pub fn hovered_month(&self) -> Option<u8> {
        self.hovered_month
    }

    pub fn take_clicked_month(&mut self) -> Option<u8> {
        self.clicked_month.take()
    }

    fn move_view_month(&mut self, delta: i32) {
        let (year, month) = add_months(self.view_year, self.view_month, delta);
        self.view_year = year;
        self.view_month = month;
    }

    fn move_active_date(&mut self, delta_days: i32) -> EventPropagation {
        let active = self
            .selected_date
            .or(self.hovered_date)
            .unwrap_or_else(|| CalendarDate::new(self.view_year, self.view_month, 1));
        let next = add_days(active, delta_days);
        self.select_date(next);
        EventPropagation::Stop
    }

    fn select_date(&mut self, date: CalendarDate) {
        let date = CalendarDate::clamped(date.year, date.month, date.day);
        self.selected_date = Some(date);
        self.clicked_date = Some(date);
        self.view_year = date.year;
        self.view_month = date.month;
        self.hovered_date = Some(date);
    }

    fn switch_to_today(&mut self) {
        self.select_date(self.today);
    }

    fn toggle_mode(&mut self) {
        self.config.mode = match self.config.mode {
            CalendarMode::Month => CalendarMode::Year,
            CalendarMode::Year => CalendarMode::Month,
        };
        self.hovered_date = None;
        self.hovered_month = None;
    }
}

#[derive(Debug, Clone, Copy)]
struct CalendarCell {
    date: CalendarDate,
    in_view_month: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CalendarControl {
    Prev,
    Next,
    Mode,
    Today,
}

const MONTH_NAMES: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

#[cfg(test)]
mod tests;

#[path = "calendar/geometry.rs"]
mod geometry;
#[path = "calendar/painting.rs"]
mod painting;

#[path = "calendar/component_contract.rs"]
mod component_contract;

#[path = "calendar/dates.rs"]
mod dates;
pub use dates::CalendarDate;
use dates::add_days;
use dates::add_months;
use dates::weekday_monday0;
