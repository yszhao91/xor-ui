//! 共用菜单面板数据和层级布局装配，命中/绘制读取同一行矩形。
use super::menu::{MenuItem, MenuMode};
use crate::core::{Point, Rect};
mod layout;
pub(super) mod popup;
mod queries;
pub(super) use layout::{build_panels, row_height};
pub(super) use queries::{bounds, command_key, contains, hit_test};

pub(super) struct PanelLayout<'a> {
    pub(super) width: f32,
    pub(super) viewport: Option<Rect>,
    pub(super) scroll_offsets: &'a [f32],
}

/// 一行保留原条目与父路径，不复制业务内容。
pub(super) struct MenuRow<'a> {
    pub(super) item: &'a MenuItem,
    pub(super) rect: Rect,
    pub(super) parent_path: Vec<String>,
}

pub(super) struct MenuPanel<'a> {
    pub(super) rect: Rect,
    pub(super) rows: Vec<MenuRow<'a>>,
    pub(super) max_scroll: f32,
    pub(super) scroll_offset: f32,
}
#[cfg(test)]
mod popup_tests;
#[cfg(test)]
mod tests;
