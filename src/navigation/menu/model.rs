//! 菜单布局、命中区与 Overlay 生命周期。
use super::*;

impl Menu {
    pub fn new(config: MenuConfig, items: Vec<MenuItem>) -> Self {
        let height = config.item_height;
        let width = Self::measure_width(&items, &config);
        Self {
            config,
            items,
            transform: ComponentTransform::new(),
            layout_props: LayoutProps::default(),
            size: (width, height),
            open_key: None,
            open_path: Vec::new(),
            hovered_key: None,
            pressed_key: None,
            clicked_key: None,
            overlay_open: false,
            overlay: OverlayController::new(),
            viewport: None,
            scroll_offsets: Vec::new(),
            focused_panel: 0,
        }
    }

    pub fn horizontal(items: Vec<MenuItem>) -> Self {
        Self::new(
            MenuConfig {
                mode: MenuMode::Horizontal,
                ..MenuConfig::default()
            },
            items,
        )
    }

    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.set_position(x, y);
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width, height);
        self.config.item_height = height;
        self
    }

    pub fn theme(mut self, theme: MenuTheme) -> Self {
        self.config.theme = theme;
        self
    }

    pub fn open_key(mut self, key: Option<impl Into<String>>) -> Self {
        self.open_key = key.map(Into::into);
        self.open_path.clear();
        self.scroll_offsets.clear();
        self.focused_panel = 0;
        self.overlay_open = self.open_key.is_some();
        self
    }

    pub fn set_open_key(&mut self, key: Option<impl Into<String>>) {
        self.open_key = key.map(Into::into);
        self.open_path.clear();
        self.scroll_offsets.clear();
        self.focused_panel = 0;
        self.overlay_open = self.open_key.is_some();
    }

    pub fn current_open_key(&self) -> Option<&str> {
        self.open_key.as_deref()
    }

    pub fn overlay_id(&self) -> crate::core::OverlayId {
        self.overlay.id()
    }

    pub fn clicked_key(&self) -> Option<&str> {
        self.clicked_key.as_deref()
    }

    /// 返回当前真实命中行的世界逻辑矩形，供自动化/宿主使用；分隔行不返回。
    pub fn command_rect(&self, command: &str) -> Option<Rect> {
        if let Some((_, rect)) = self
            .item_rects()
            .into_iter()
            .find(|(i, _)| self.items[*i].key == command && !self.items[*i].separator)
        {
            return Some(self.transform.local_rect_to_world(rect));
        }
        let root = self.open_key.as_deref()?;
        self.open_panels()
            .iter()
            .flat_map(|panel| &panel.rows)
            .find(|row| {
                !row.item.separator && command_key(root, &row.parent_path, &row.item.key) == command
            })
            .map(|row| self.transform.local_rect_to_world(row.rect))
    }

    pub fn take_clicked_key(&mut self) -> Option<String> {
        self.clicked_key.take()
    }
    /// 顶层条目的真实总宽度；标题栏等组合控件据此保留拖动槽。
    pub fn content_width(&self) -> f32 {
        Self::measure_width(&self.items, &self.config)
    }

    pub(super) fn measure_width(items: &[MenuItem], config: &MenuConfig) -> f32 {
        match config.mode {
            MenuMode::Horizontal => items
                .iter()
                .map(|item| Self::item_width(item, config))
                .sum(),
            MenuMode::Vertical | MenuMode::Inline => config.dropdown_width,
        }
    }

    pub(super) fn item_width(item: &MenuItem, config: &MenuConfig) -> f32 {
        item.width.unwrap_or(
            measure_menu_text(&item.label, 13.0)
                + config.item_height
                + if item.icon.is_some() || item.checked {
                    22.0
                } else {
                    0.0
                },
        )
    }

    pub(super) fn item_rects(&self) -> Vec<(usize, Rect)> {
        match self.config.mode {
            MenuMode::Horizontal => {
                let mut x = 0.0;
                self.items
                    .iter()
                    .enumerate()
                    .map(|(index, item)| {
                        let width = Self::item_width(item, &self.config);
                        let rect = Rect::new(x, 0.0, width, self.config.item_height);
                        x += width;
                        (index, rect)
                    })
                    .collect()
            }
            MenuMode::Vertical | MenuMode::Inline => self
                .items
                .iter()
                .enumerate()
                .map(|(index, _)| {
                    (
                        index,
                        Rect::new(
                            0.0,
                            index as f32 * self.config.item_height,
                            self.size.0,
                            self.config.item_height,
                        ),
                    )
                })
                .collect(),
        }
    }

    pub(super) fn opened_item_and_rect(&self) -> Option<(&MenuItem, Rect)> {
        let open_key = self.open_key.as_deref()?;
        self.item_rects().into_iter().find_map(|(index, rect)| {
            self.items
                .get(index)
                .filter(|item| item.key == open_key && !item.disabled && !item.separator)
                .map(|item| (item, rect))
        })
    }

    pub(super) fn top_item_at(&self, point: Point) -> Option<usize> {
        self.item_rects().into_iter().find_map(|(index, rect)| {
            self.items
                .get(index)
                .filter(|item| !item.disabled && !item.separator && rect.contains(point))
                .map(|_| index)
        })
    }

    pub(super) fn open_panels(&self) -> Vec<crate::navigation::menu_hierarchy::MenuPanel<'_>> {
        let Some((item, item_rect)) = self.opened_item_and_rect() else {
            return Vec::new();
        };
        build_panels(
            self.config.mode,
            item_rect,
            item,
            &self.open_path,
            PanelLayout {
                width: self.config.dropdown_width,
                viewport: self.viewport,
                scroll_offsets: &self.scroll_offsets,
            },
        )
    }

    pub(super) fn is_inside_open_dropdown(&self, point: Point) -> bool {
        contains(&self.open_panels(), point)
    }

    pub fn is_inside_interaction_area(&self, point: Point) -> bool {
        self.local_bounds().contains(point) || self.is_inside_open_dropdown(point)
    }

    pub(super) fn overlay_bounds(&self) -> Option<Rect> {
        self.opened_item_and_rect()?;
        let menu = Rect::new(0.0, 0.0, self.size.0, self.size.1);
        Some(
            self.transform
                .local_rect_to_world(bounds(menu, &self.open_panels())),
        )
    }

    pub(super) fn clear_open_menu(&mut self) {
        self.open_key = None;
        self.open_path.clear();
        self.scroll_offsets.clear();
        self.focused_panel = 0;
        self.overlay_open = false;
        self.pressed_key = None;
    }

    pub(super) fn open_menu_overlay(&mut self, ctx: &mut EventCtx) {
        if let Some(bounds) = self.overlay_bounds() {
            // open_key/set_open_key已经发布持久状态，协调入口负责本次事件立即注册或更新。
            self.overlay
                .reconcile(ctx, &mut self.overlay_open, bounds, false);
        }
    }

    pub(super) fn close_open_menu(&mut self, ctx: &mut EventCtx) -> OverlayTransition {
        let outcome = self.overlay.close(ctx, &mut self.overlay_open);
        if outcome == OverlayTransition::Closed || self.open_key.is_some() {
            self.clear_open_menu();
        }
        outcome
    }

    pub(super) fn synchronize_overlay(&mut self, ctx: &EventCtx) -> bool {
        if self.overlay.synchronize(ctx, &mut self.overlay_open) == OverlayTransition::Closed {
            self.hovered_key = None;
            self.clear_open_menu();
            true
        } else {
            false
        }
    }
}
