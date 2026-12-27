//! 标签绘制和事件共用的本地 DIP 几何。只允许命中上一帧实际展示的实例。
use super::*;

#[derive(Debug, Clone)]
pub(super) struct TabLayout {
    pub placement: TabPlacement,
    pub bar: Rect,
    pub viewport: Rect,
    pub items: Vec<(crate::ComponentId, Rect)>,
    pub arrows: Option<(Rect, Rect)>,
    pub add: Option<Rect>,
    pub min_scroll: f32,
    pub scroll: f32,
}

impl Tabs {
    /// 沿横向或纵向主轴排布，所有操作按钮在可滚动区域外。
    pub(super) fn measure_strip(&mut self, ctx: &UIRenderContext) -> TabLayout {
        let bar = self.bar_rect();
        let vertical = self.vertical();
        let length = if vertical { bar.height } else { bar.width };
        let slice = |p: f32, span: f32| {
            if vertical {
                Rect::new(bar.x, bar.y + p, bar.width, span)
            } else {
                Rect::new(bar.x + p, bar.y, span, bar.height)
            }
        };
        let gutter = self
            .config
            .tab_bar_gutter
            .unwrap_or(if vertical {
                0.
            } else {
                self.theme.horizontal_item_gutter
            })
            .max(0.);
        let margin = if vertical {
            0.
        } else {
            Self::TAB_BAR_MARGIN.min(length * 0.25)
        };
        let extra = &self.config.tab_bar_extra_content;
        let left =
            !vertical && matches!(extra, Some(TabBarExtraContent::Both { left: Some(_), .. }));
        let right = !vertical
            && matches!(
                extra,
                Some(
                    TabBarExtraContent::Single(_) | TabBarExtraContent::Both { right: Some(_), .. }
                )
            );
        let reserve = 100.0_f32.min(length * 0.25);
        let start = margin + if left { reserve } else { 0. };
        let end = length - margin - if right { reserve } else { 0. };
        let add = (self.config.tab_type == TabType::EditableCard
            && !self.config.hide_add
            && end - start >= 24.)
            .then(|| {
                let area = slice(end - 24., 24.);
                Rect::new(
                    area.x + (area.width - 20.) * 0.5,
                    area.y + (area.height - 20.) * 0.5,
                    20.,
                    20.,
                )
            });
        let available = (end - start - if add.is_some() { 24. } else { 0. }).max(0.);
        self.cached_tab_widths.clear();
        let font = self.get_font_size();
        let padding = self.get_tab_padding().0;
        for tab in &self.tabs {
            let mut width = ctx.measure_text(&tab.label, font) + 2. * padding;
            if tab.icon.is_some() {
                width += font + 8.;
            }
            if self.config.tab_type == TabType::EditableCard && tab.closable {
                width += 24.;
            }
            width = width
                .max(self.config.min_tab_width.unwrap_or(0.))
                .min(self.config.max_tab_width.unwrap_or(f32::MAX));
            self.cached_tab_widths.push(if vertical {
                self.get_tab_bar_height().max(1.)
            } else {
                width.max(1.)
            });
        }
        let total = self.cached_tab_widths.iter().sum::<f32>()
            + self.tabs.len().saturating_sub(1) as f32 * gutter;
        let overflow = total > available;
        let button = if overflow && !vertical {
            Self::OVERFLOW_CONTROL_WIDTH.min(available * 0.33)
        } else {
            0.
        };
        let arrows = (button > 0.).then(|| {
            (
                slice(start, button),
                slice(start + available - button, button),
            )
        });
        let span = (available - 2. * button).max(0.);
        let min_scroll = -(total - span).max(0.);
        if self.layout.as_ref().is_some_and(|old| {
            old.placement != self.config.tab_placement
                || old.viewport != slice(start + button, span)
        }) {
            self.reveal_active = true;
        }
        if self.reveal_active {
            if let Some(i) = self
                .tabs
                .iter()
                .position(|tab| tab.key == self.config.active_key)
            {
                let a = self.cached_tab_widths[..i].iter().sum::<f32>() + i as f32 * gutter;
                let b = a + self.cached_tab_widths[i].min(span);
                self.scroll_offset = self.scroll_offset.clamp(-a, (span - b).max(-a));
            }
            self.reveal_active = false;
        }
        self.scroll_offset = self.scroll_offset.clamp(min_scroll, 0.);
        let mut cursor = start + button + self.scroll_offset;
        if self.config.centered && !overflow {
            cursor += (span - total) * 0.5;
        }
        let mut items = self.layout.take().map(|l| l.items).unwrap_or_default();
        items.clear();
        for (tab, width) in self.tabs.iter().zip(&self.cached_tab_widths) {
            items.push((tab.instance_id(), slice(cursor, *width)));
            cursor += *width + gutter;
        }
        TabLayout {
            placement: self.config.tab_placement,
            bar,
            viewport: slice(start + button, span),
            items,
            arrows,
            add,
            min_scroll,
            scroll: self.scroll_offset,
        }
    }
}
