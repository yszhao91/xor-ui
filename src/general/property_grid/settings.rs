//! 设置专用呈现复用原属性编辑、撤销、弹层和滚动，不另建表单值源。
use super::*;
#[derive(Debug, Clone, Default)]
pub(crate) struct SettingsPresentation {
    pub descriptions: std::collections::HashMap<String, String>,
    pub category: Option<String>,
    pub modified_only: bool,
}
impl PropertyGrid {
    pub(crate) fn settings_presentation(&self) -> Option<SettingsPresentation> {
        self.settings.clone()
    }
    pub(crate) fn set_settings_presentation(&mut self, settings: Option<SettingsPresentation>) {
        self.settings = settings;
        if self.settings.is_some() {
            for section in &mut self.sections {
                section.reorderable = false;
                section.removable = false;
            }
        }
        self.clamp_scroll();
    }
    pub(crate) fn finish_pending_edit(&mut self) -> Result<(), String> {
        if self
            .edit
            .as_ref()
            .is_some_and(|edit| edit.input.has_ime_preedit())
        {
            return Err(crate::t("editor.documents.finish_ime"));
        }
        if self.edit.is_some() {
            self.commit_edit();
        }
        if self.edit.is_some() {
            return Err(self
                .last_error
                .clone()
                .unwrap_or_else(|| crate::t("editor.documents.finish_ime")));
        }
        Ok(())
    }
    pub(super) fn settings_matches(
        &self,
        section: &PropertyGridSection,
        item: &PropertyGridItem,
    ) -> bool {
        let settings = self.settings.as_ref().expect("设置呈现已启用");
        if settings
            .category
            .as_ref()
            .is_some_and(|category| category != &section.key)
        {
            return false;
        }
        let query = self.query.to_lowercase();
        if (settings.modified_only || query.split_whitespace().any(|word| word == "@modified"))
            && !item.is_modified()
        {
            return false;
        }
        let haystack = format!(
            "{} {} {} {} {}",
            section.key,
            section.title,
            item.key,
            item.label,
            settings
                .descriptions
                .get(&item.key)
                .map_or("", String::as_str)
        )
        .to_lowercase();
        query
            .split_whitespace()
            .filter(|word| *word != "@modified")
            .all(|word| haystack.contains(word))
    }
}
pub(super) fn item_geometry(x: f32, y: f32, width: f32, description: bool) -> (Rect, Rect, Rect) {
    let control_y = if description { 66. } else { 46. };
    (
        Rect::new(x, y, width, control_y + 40.),
        Rect::new(x, y, width, 30.),
        Rect::new(x + 8., y + control_y, (width - 24.).clamp(1., 440.), 28.),
    )
}
pub(super) fn render_details(
    ctx: &mut UIRenderContext,
    row: PropertyGridRow,
    item: &PropertyGridItem,
    description: &str,
) {
    let rect = row.rect;
    if item.is_modified() {
        ctx.fill_rounded_rect(
            Rect::new(rect.x, rect.y + 6., 3., rect.height - 12.),
            3.,
            rect.height - 12.,
            0.,
            ctx.theme.colors.primary,
        );
    }
    let key = item.key.replace('/', ".");
    let key = crate::core::text_fit::fit_text(ctx, &key, (rect.width - 24.).max(0.), 11.);
    ctx.draw_text(
        &key,
        Point::new(rect.x + 8., rect.y + 31.),
        TextAlign::Left,
        TextBaseline::Middle,
        ctx.theme.colors.text_tertiary,
        11.,
    );
    let description =
        crate::core::text_fit::fit_text(ctx, description, (rect.width - 24.).max(0.), 12.);
    ctx.draw_text(
        &description,
        Point::new(rect.x + 8., rect.y + 50.),
        TextAlign::Left,
        TextBaseline::Middle,
        ctx.theme.colors.text_secondary,
        12.,
    );
}
pub(super) fn render_section(ctx: &mut UIRenderContext, row: Rect, section: &PropertyGridSection) {
    ctx.draw_icon_key(
        if section.expanded {
            "codicon:chevron-down"
        } else {
            "codicon:chevron-right"
        },
        Point::new(row.x + 2., row.y + 8.),
        16.,
        ctx.theme.colors.text_secondary,
    );
    let title =
        crate::core::text_fit::fit_text(ctx, &section.title, (row.width - 26.).max(0.), 17.);
    ctx.draw_text(
        &title,
        Point::new(row.x + 24., row.y + 16.),
        TextAlign::Left,
        TextBaseline::Middle,
        ctx.theme.colors.text_primary,
        17.,
    );
}
