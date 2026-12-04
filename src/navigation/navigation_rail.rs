//! 竖向功能 Tab：复用原 Toolbar 和 ScrollView，不持有领域状态或第二个执行器。
use crate::core::component::{Component, ComponentContainer, ComponentTransform, EventPropagation};
use crate::core::{EventCtx, LayoutProps, Rect, Transform2D, UIRenderContext, UiEvent};
use crate::general::{Toolbar, ToolbarAppearance, ToolbarConfig, ToolbarItem};
use crate::impl_component_layout_props;
mod keyboard;
#[cfg(test)]
mod tests;
use crate::layout::{ScrollBarConfig, ScrollView, ScrollViewConfig};

/// 可滚动的功能导航栏。动作仍以原稳定 key 导出，选中由外部面板投影。
pub struct NavigationRail {
    id: crate::core::ComponentId,
    transform: ComponentTransform,
    layout_props: LayoutProps,
    size: (f32, f32),
    scroll: ScrollView,
    footer: Toolbar,
    focus_key: Option<String>,
    focused: bool,
}
impl Default for NavigationRail {
    fn default() -> Self {
        let mut scroll = ScrollView::new(ScrollViewConfig {
            scrollbar: ScrollBarConfig {
                width: 6.0,
                ..Default::default()
            },
            ..Default::default()
        });
        scroll.add_child(Box::new(Toolbar::with_config(
            Vec::new(),
            ToolbarConfig {
                appearance: ToolbarAppearance::NavigationRail,
                padding_x: 4.0,
                gap: 6.0,
                button_height: 46.0,
                icon_size: 20.0,
                show_surface: false,
                ..Default::default()
            },
        )));
        Self {
            id: crate::core::ComponentId::new_v4(),
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (60.0, 600.0),
            scroll,
            footer: Toolbar::with_config(
                Vec::new(),
                ToolbarConfig {
                    appearance: ToolbarAppearance::NavigationRail,
                    padding_x: 4.0,
                    gap: 6.0,
                    button_height: 46.0,
                    icon_size: 20.0,
                    show_surface: false,
                    ..Default::default()
                },
            ),
            focus_key: None,
            focused: false,
        }
    }
}
impl NavigationRail {
    /// 读取原FocusManager登记的稳定Owner，隐藏或零尺寸后仍可补达原Blur。
    pub(crate) fn focus_id(&self) -> crate::core::ComponentId {
        self.id
    }
    /// 紧凑图标活动栏使用 48px 行与 24px 图标；主列表与固定尾部共用同一尺寸。
    /// 文案由调用方保留在 tooltip，避免在窄栏内裁切标题。
    pub fn set_compact(&mut self, compact: bool) {
        let configure = |toolbar: &mut Toolbar| {
            toolbar.config.padding_x = if compact { 0.0 } else { 4.0 };
            toolbar.config.gap = if compact { 0.0 } else { 6.0 };
            toolbar.config.button_height = if compact { 48.0 } else { 46.0 };
            toolbar.config.icon_size = if compact { 24.0 } else { 20.0 };
        };
        configure(self.toolbar());
        configure(&mut self.footer);
        self.scroll.config.scrollbar.width = if compact { 0.0 } else { 6.0 };
        self.scroll.config.scrollbar.always_show = !compact;
    }
    fn toolbar(&mut self) -> &mut Toolbar {
        // 子项在构造时唯一装配，后续目录更新只修改原 Toolbar 的条目。
        self.scroll.children_mut()[0]
            .as_any_mut()
            .downcast_mut()
            .expect("导航栏工具组件")
    }
    /// 目录由宿主注入，不重置滚动、按压或捕获。
    pub fn set_items(&mut self, items: Vec<ToolbarItem>) {
        self.toolbar().items = items;
    }
    /// 固定在底部的全局入口；不随功能列表滚动，短窗优先保留底部操作。
    /// key 必须与主列表互异，选择和动作仍使用同一通道。
    pub fn set_footer_items(&mut self, items: Vec<ToolbarItem>) {
        self.footer.items = items;
    }
    /// 面板投影是唯一选中来源；控件不会创建独立业务页。
    pub fn select(&mut self, key: Option<&str>) {
        for item in &mut self.toolbar().items {
            item.active = Some(item.key.as_str()) == key;
        }
        for item in &mut self.footer.items {
            item.active = Some(item.key.as_str()) == key;
        }
    }
    /// 可用性与外部面板生命周期同步，禁用条目不导出动作。
    pub fn set_item_disabled(&mut self, key: &str, disabled: bool) {
        if let Some(item) = self.toolbar().items.iter_mut().find(|item| item.key == key) {
            item.disabled = disabled;
        }
        if let Some(item) = self.footer.items.iter_mut().find(|item| item.key == key) {
            item.disabled = disabled;
        }
    }
    /// 根据原布局调整尺寸；始终预留滚动槽，溢出时不会改变图标命中列。
    pub fn set_bounds(&mut self, rect: Rect) {
        self.transform.set_position(rect.x, rect.y);
        self.size = (rect.width, rect.height);
        let count = self.toolbar().items.len();
        let step = self.toolbar().config.button_height + self.toolbar().config.gap;
        let padding = self.toolbar().config.padding_x * 2.0;
        let footer_height = if self.footer.items.is_empty() {
            0.0
        } else {
            (padding + self.footer.items.len() as f32 * step).min(rect.height)
        };
        let body_height = (rect.height - footer_height).max(0.0);
        let height = (padding + count as f32 * step).max(body_height);
        let width = (rect.width - self.scroll.config.scrollbar.width).max(0.0);
        self.toolbar().size = (width, height);
        self.toolbar().config.height = height;
        self.scroll
            .set_viewport(Rect::new(0.0, 0.0, rect.width, body_height));
        self.scroll.set_content_size(width, height);
        self.footer.transform.set_position(0.0, body_height);
        self.footer.size = (rect.width, footer_height);
        self.footer
            .update_transform(&self.transform.world_transform);
        self.scroll
            .update_transform(&self.transform.world_transform);
    }
    /// 宿主消费后即清空本次点击。
    pub fn take_invoked_action(&mut self) -> Option<String> {
        self.footer
            .take_clicked_key()
            .or_else(|| self.toolbar().take_clicked_key())
    }
    /// 提示和自动化共用滚动后的真实世界矩形。
    pub fn item_rect(&mut self, key: &str) -> Option<Rect> {
        if let Some(rect) = self.footer.item_rect(key) {
            return Some(self.footer.transform.local_rect_to_world(rect));
        }
        self.scroll.layout_children();
        let rect = self.toolbar().item_rect(key)?;
        let offset = self.scroll.scroll_offset;
        let (x, y) = self
            .scroll
            .transform
            .local_to_world(rect.x - offset.x, rect.y - offset.y);
        let (right, bottom) = self
            .scroll
            .transform
            .local_to_world(rect.right() - offset.x, rect.bottom() - offset.y);
        Some(Rect::new(x, y, right - x, bottom - y))
    }
    /// 返回悬停的原描述及实际屏幕位置，不用内部 key 代替可读标题。
    pub fn hovered_item(&mut self) -> Option<(ToolbarItem, Rect)> {
        if let Some(key) = self.footer.hovered_key().map(str::to_string) {
            let item = self
                .footer
                .items
                .iter()
                .find(|item| item.key == key)?
                .clone();
            return Some((item, self.item_rect(&key)?));
        }
        let key = self.toolbar().hovered_key()?.to_string();
        let item = self
            .toolbar()
            .items
            .iter()
            .find(|item| item.key == key)?
            .clone();
        Some((item, self.item_rect(&key)?))
    }
}
impl Component for NavigationRail {
    impl_component_layout_props!();
    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }
    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }
    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
    fn visit_children_mut(&mut self, visitor: &mut dyn FnMut(&mut dyn Component)) {
        visitor(&mut self.scroll);
        visitor(&mut self.footer);
    }
    fn focus_registration(&self) -> Option<crate::core::FocusRegistration> {
        (self.size.0 > 0.0 && self.size.1 > 0.0)
            .then(|| crate::core::FocusRegistration::new(self.id))
    }
    fn update_transform(&mut self, parent: &Transform2D) -> bool {
        let changed = self.transform.update_world_transform(parent);
        self.scroll
            .update_transform(&self.transform.world_transform);
        self.footer
            .update_transform(&self.transform.world_transform);
        changed
    }
    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        self.scroll.config.scrollbar.color = ctx.theme.colors.text_tertiary;
        self.scroll.config.scrollbar.hover_color = ctx.theme.colors.text_secondary;
        self.scroll.config.scrollbar.active_color = ctx.theme.colors.primary;
        self.scroll.config.scrollbar.track_color = ctx.theme.colors.bg_layout;
        Component::render(&mut self.scroll, ctx);
        Component::render(&mut self.footer, ctx);
        self.draw_keyboard_focus(ctx);
    }
    fn handle_event(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> EventPropagation {
        if let Some(result) = self.handle_navigation_key(ctx, event) {
            return result;
        }
        let inside = self
            .transform
            .event_point_to_local(event)
            .is_some_and(|point| self.local_bounds().contains(point));
        if inside && event.is_primary_pointer_event(crate::core::PointerPhase::Down) {
            ctx.request_focus(self.id);
            self.focus_pointer_item(event);
        }
        let result = Component::handle_event(&mut self.footer, ctx, event);
        if result == EventPropagation::Stop {
            return result;
        }
        Component::handle_event(&mut self.scroll, ctx, event)
    }
    fn reconcile_runtime_state(&mut self, ctx: &mut EventCtx) {
        self.reconcile_navigation_focus(ctx);
    }
    fn clear_hover_state(&mut self, ctx: &mut EventCtx) {
        self.toolbar().clear_hover_state(ctx);
        self.footer.clear_hover_state(ctx);
    }
    fn cancel_pointer_interaction(&mut self, ctx: &mut EventCtx) {
        self.scroll.cancel_pointer_interaction(ctx);
        self.toolbar().cancel_pointer_interaction(ctx);
        self.footer.cancel_pointer_interaction(ctx);
    }
}
