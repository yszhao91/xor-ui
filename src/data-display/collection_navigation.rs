//! 集合键盘导航只使用本页或展开后的行号，内容与选择规则留给对应控件。
use crate::{ComponentId, EventCtx, KeyCode, UiEvent};
use std::ops::Range;

pub(super) fn key(ctx: &EventCtx, id: ComponentId, event: &UiEvent) -> Option<KeyCode> {
    match event {
        UiEvent::Keyboard(k)
            if k.is_down() && ctx.has_focus(id) && !(k.alt || k.ctrl || k.meta || k.shift) =>
        {
            Some(k.key)
        }
        _ => None,
    }
}

/// 已到边界时保留当前行，不分配完整的行号数组，也不跨进其它页。
pub(super) fn destination(
    key: KeyCode,
    mut rows: Range<usize>,
    current: Option<usize>,
    enabled: impl Fn(usize) -> bool,
) -> Option<usize> {
    let current = current.filter(|i| rows.contains(i) && enabled(*i));
    match key {
        KeyCode::Down | KeyCode::Home => {
            if key == KeyCode::Down
                && let Some(i) = current
            {
                rows.start = i + 1;
            }
            rows.find(|i| enabled(*i)).or(current)
        }
        KeyCode::Up | KeyCode::End => {
            if key == KeyCode::Up
                && let Some(i) = current
            {
                rows.end = i;
            }
            rows.rev().find(|i| enabled(*i)).or(current)
        }
        _ => None,
    }
}

/// 逻辑像素，优先让导航目标完整可见。视口不足一行时保持行首可见。
pub(super) fn reveal(offset: f32, top: f32, row: f32, height: f32) -> f32 {
    offset.clamp((top + row - height).min(top).max(0.), top.max(0.))
}

/// 焦点只属于已经挂载的实例。克隆后重建身份，不能复制旧实例的焦点画面。
#[derive(Debug, Default)]
pub(super) struct CollectionFocus(bool);

impl Clone for CollectionFocus {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl CollectionFocus {
    pub(super) fn update(&mut self, ctx: &mut EventCtx, id: ComponentId, event: &UiEvent) {
        if matches!(event, UiEvent::Blur(_) | UiEvent::Focus(_)) && self.0 != ctx.has_focus(id) {
            self.0 = ctx.has_focus(id);
            ctx.request_redraw();
        }
    }

    pub(super) fn paint(&self, ctx: &mut crate::UIRenderContext, b: crate::Rect) {
        if self.0 && b.width > 4. && b.height > 4. {
            ctx.stroke_rounded_rect(
                crate::Rect::new(b.x + 1., b.y + 1., b.width - 2., b.height - 2.),
                2.,
                1.,
                ctx.theme.colors.primary,
                None,
            );
        }
    }
}
