//! 属性正文和动态内联编辑器绘制，聚合组件只负责装配。
use super::*;

impl PropertyGrid {
    pub(super) fn render_grid(&mut self, ctx: &mut UIRenderContext) {
        self.popup_viewport = Some((ctx.width as f32, ctx.height as f32));
        self.sync_editor_rect();
        let theme = ctx.theme.clone();
        ctx.push_clip(self.local_bounds());

        if self.config.show_surface {
            let surface = Rect::new(0.0, 0.0, self.size.0, self.size.1);
            let mut surface = StyledSurface::from_rect(surface).style(
                StyleProps::new()
                    .size(surface.width, surface.height)
                    .background(theme.colors.bg_container)
                    .border_width(1.0)
                    .border_color(theme.colors.border),
            );
            Component::render(&mut surface, ctx);
        }

        for row in self.rows() {
            match row.target {
                PropertyGridTarget::Group(section, item) => {
                    if let Some(group) = &self.sections[section].items[item].group {
                        groups::render_group_header(
                            ctx,
                            row.rect,
                            group,
                            self.group_expanded(section, item),
                        );
                    }
                }
                PropertyGridTarget::Section(section_index) => {
                    let Some(section) = self.sections.get(section_index) else {
                        continue;
                    };
                    if self.settings.is_some() {
                        super::settings::render_section(ctx, row.rect, section);
                    } else {
                        render_section_header(ctx, row.rect, section, &theme);
                    }
                }
                PropertyGridTarget::Item(section_index, item_index) => {
                    let target = PropertyGridTarget::Item(section_index, item_index);
                    let passive_value_mask = self.passive_value_mask(target);
                    let Some(item) = self
                        .sections
                        .get(section_index)
                        .and_then(|section| section.items.get(item_index))
                    else {
                        continue;
                    };
                    let state = PropertyRowRenderState {
                        hovered: self.hovered_target == Some(target),
                        active: self.active_target == Some(target),
                        pressed: self.pressed_target == Some(target),
                        passive_value_mask,
                    };
                    let preview = match &item.value {
                        PropertyGridValue::Asset(reference) => self.asset_preview(reference),
                        _ => None,
                    };
                    render_property_row(ctx, row, item, state, &theme, preview);
                    if let Some(settings) = &self.settings {
                        super::settings::render_details(
                            ctx,
                            row,
                            item,
                            settings
                                .descriptions
                                .get(&item.key)
                                .map_or("", String::as_str),
                        );
                    }
                }
            }
        }

        let editor_rect = self.editor_rect();
        if let Some(edit) = &mut self.edit {
            // 父Grid、字段轴与Input自身正文裁剪取交集，滚动和父变换只应用一次。
            if let Some(rect) = editor_rect {
                ctx.push_clip(rect);
            }
            Component::render(&mut edit.input, ctx);
            if editor_rect.is_some() {
                ctx.pop_clip();
            }
        }

        if let Some(error) = &self.last_error {
            let mut error = StyledText::new(error)
                .position(
                    self.config.padding_x + 4.0,
                    self.size.1 - self.config.padding_y - 16.0,
                )
                .align(TextAlign::Left)
                .baseline(TextBaseline::Bottom)
                .style(
                    StyleProps::new()
                        .size(
                            (self.size.0 - self.config.padding_x * 2.0 - 8.0).max(0.0),
                            16.0,
                        )
                        .color(theme.colors.error)
                        .font_size(10.0),
                );
            Component::render(&mut error, ctx);
        }
        // 触发字段属于滚动正文；只有Select自己的弹层主动脱离祖先裁剪。
        self.sync_select_rect();
        if let Some(edit) = &mut self.select_edit {
            Component::render(&mut edit.select, ctx);
        }
        self.render_scrollbar(ctx);
        self.sync_color_rect();
        if let Some(edit) = &mut self.color_edit {
            Component::render(&mut edit.picker, ctx);
        }
        ctx.pop_clip();
    }
}
