//! Panel功能标签使用紧凑文字与下划线；命中复用同一布局，不套用文件Tab图标和圆角。
use super::super::*;

impl DockLayout {
    pub(in crate::core::dock) fn view_tab_layouts(
        tabs: &[PanelTab],
        rect: Rect,
        reserved: f32,
    ) -> Vec<DockTabLayout> {
        let available = (rect.width - reserved).max(0.0);
        let widths: Vec<f32> = tabs
            .iter()
            .map(|tab| {
                tab.label
                    .chars()
                    .map(|c| if c.is_ascii() { 7.0 } else { 13.0 })
                    .sum::<f32>()
                    + 24.0
            })
            .collect();
        let scale = (available / widths.iter().sum::<f32>().max(1.0)).min(1.0);
        let mut x = rect.x + 8.0;
        widths
            .into_iter()
            .enumerate()
            .map(|(index, width)| {
                let width = width * scale;
                let layout = DockTabLayout {
                    index,
                    tab_rect: Rect::new(x, rect.y, width, DOCK_TAB_BAR_HEIGHT),
                    close_rect: None,
                };
                x += width;
                layout
            })
            .collect()
    }
}
