//! 横向标签绘制与原指示器更新。
use super::*;

impl Tabs {
    pub(super) fn render_horizontal(&mut self, ctx: &mut UIRenderContext) {
        let tab_bar_height = self.get_tab_bar_height();
        let tab_bar_y = match self.config.tab_placement {
            TabPlacement::Top => 0.0,
            TabPlacement::Bottom => self.size.1 - tab_bar_height,
            _ => 0.0,
        };

        // 获取主题颜色
        let _bg_container = ctx.theme.colors.bg_container;
        let _border_color = ctx.theme.colors.border;
        let border_secondary = ctx.theme.colors.border_secondary;

        // Line 类型：绘制底部边框
        if self.config.tab_type == TabType::Line {
            let border_y = if self.config.tab_placement == TabPlacement::Top {
                tab_bar_y + tab_bar_height - 1.0
            } else {
                tab_bar_y
            };

            ctx.fill_rounded_rect(
                Rect {
                    x: 0.0,
                    y: border_y,
                    width: self.size.0,
                    height: 1.0,
                },
                self.size.0,
                1.0,
                0.0,
                border_secondary,
            );
        }

        // 计算标签位置和宽度
        let (padding_h, _padding_v) = self.get_tab_padding();
        let font_size = self.get_font_size();
        let gutter = self
            .config
            .tab_bar_gutter
            .unwrap_or(self.theme.horizontal_item_gutter);

        // 计算每个标签的宽度
        let mut total_width = 0.0;
        let mut tab_widths = Vec::new();

        for tab in &self.tabs {
            let icon_width = if tab.icon.is_some() {
                font_size + 8.0
            } else {
                0.0
            };
            // 使用精确的文本宽度测量
            let text_width = ctx.measure_text(&tab.label, font_size);
            let close_width = if self.config.tab_type == TabType::EditableCard && tab.closable {
                16.0 + 8.0 // 关闭按钮 + 间距
            } else {
                0.0
            };

            let mut tab_width = match self.config.tab_type {
                TabType::Line => {
                    // Line 类型：水平 padding 为 0，只有文本和图标
                    icon_width + text_width + close_width
                }
                TabType::Card | TabType::EditableCard => {
                    // Card 类型：有水平 padding
                    icon_width + text_width + close_width + padding_h * 2.0
                }
            };

            // 应用最小/最大宽度约束
            if let Some(min_width) = self.config.min_tab_width {
                tab_width = tab_width.max(min_width);
            }
            if let Some(max_width) = self.config.max_tab_width {
                tab_width = tab_width.min(max_width);
            }

            tab_widths.push(tab_width);
            total_width += tab_width;
        }

        // 缓存tab宽度供事件处理使用
        self.cached_tab_widths = tab_widths.clone();

        // 添加间距
        if !tab_widths.is_empty() {
            total_width += gutter * (tab_widths.len() - 1) as f32;
        }

        let overflow = self.horizontal_overflow_metrics(total_width, tab_bar_y, tab_bar_height);

        // 如果内容超出容器宽度，限制滚动范围
        if overflow.overflow {
            self.scroll_offset = self.scroll_offset.clamp(overflow.min_scroll, 0.0);
        } else {
            // 内容未超出，重置滚动
            self.scroll_offset = 0.0;
        }

        if overflow.overflow {
            ctx.push_clip(Rect::new(
                overflow.viewport_start,
                tab_bar_y,
                overflow.viewport_width,
                tab_bar_height,
            ));
        }

        // 应用滚动偏移
        let mut tab_x = overflow.tab_start + self.scroll_offset;

        // 渲染每个标签
        for (idx, tab) in self.tabs.iter().enumerate() {
            let tab_width = tab_widths[idx];
            let is_active = tab.key == self.config.active_key;
            let is_hovered = self.hovered_tab == Some(idx);
            let is_disabled = tab.disabled;

            self.render_tab(
                ctx,
                tab,
                Rect::new(tab_x, tab_bar_y, tab_width, tab_bar_height),
                TabVisualState {
                    active: is_active,
                    hovered: is_hovered,
                    disabled: is_disabled,
                    index: idx,
                },
            );

            // 更新指示器位置（仅对激活的标签）
            if is_active {
                let (pos, width) = self.calculate_indicator_metrics(tab_x, tab_width);
                self.indicator_position = pos;
                self.indicator_width = width;
            }

            tab_x += tab_width + gutter;
        }

        // 绘制指示器（Line 类型）
        if self.config.tab_type == TabType::Line && self.indicator_width > 0.0 {
            let indicator_height = 2.0;
            let indicator_y = if self.config.tab_placement == TabPlacement::Top {
                tab_bar_y + tab_bar_height - indicator_height
            } else {
                tab_bar_y
            };

            ctx.fill_rounded_rect(
                Rect {
                    x: self.indicator_position,
                    y: indicator_y,
                    width: self.indicator_width,
                    height: indicator_height,
                },
                self.indicator_width,
                indicator_height,
                1.0,
                self.theme.ink_bar_color,
            );
        }

        if overflow.overflow {
            ctx.pop_clip();
        }

        // 渲染额外内容
        self.render_extra_content(ctx, tab_bar_y, tab_bar_height, font_size);

        // 渲染添加按钮（editable-card 模式）
        if self.config.tab_type == TabType::EditableCard && !self.config.hide_add {
            self.render_add_button(ctx, tab_x, tab_bar_y, tab_bar_height);
        }

        self.render_overflow_controls(ctx, overflow);
    }
}
