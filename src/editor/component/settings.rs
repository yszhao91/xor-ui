//! 原Inspector在设置页使用纵向说明布局，模型/历史仍由原会话唯一持有。
use super::*;
impl EditorInspector {
    pub(crate) fn reset_settings_layout(&mut self) {
        self.grid.set_settings_presentation(None);
    }
    pub(crate) fn configure_settings_layout(
        &mut self,
        descriptions: std::collections::HashMap<String, String>,
        category_navigation_visible: bool,
    ) {
        let mut settings = self.grid.settings_presentation().unwrap_or_default();
        settings.descriptions = descriptions;
        // 隐藏分类导航时只撤回呈现过滤，不提交或重建原Input草稿。
        if !category_navigation_visible {
            settings.category = None;
        }
        self.grid.set_settings_presentation(Some(settings));
        self.search.config.placeholder = t("vscode.settings_search");
        self.search.config.style = Some(StyleProps::new().border_radius(2.).font_size(13.));
    }
    pub(crate) fn settings_category(&self) -> Option<String> {
        self.grid
            .settings_presentation()
            .and_then(|settings| settings.category)
    }
    pub(crate) fn filter_settings_category(
        &mut self,
        key: Option<String>,
        ctx: &mut EventCtx,
    ) -> Result<(), String> {
        self.finish_pending_setting(ctx)?;
        let mut settings = self.grid.settings_presentation().unwrap_or_default();
        settings.category = key;
        self.grid.set_settings_presentation(Some(settings));
        self.grid.set_scroll_offset(0.);
        Ok(())
    }
    pub(crate) fn finish_pending_setting(&mut self, ctx: &mut EventCtx) -> Result<(), String> {
        let restore_owned_focus = self.grid_owns_runtime_focus(ctx);
        self.grid.finish_pending_edit()?;
        if let Some(action) = self.grid.take_action() {
            self.apply_grid_action(ctx, action, restore_owned_focus);
        }
        Ok(())
    }
}
