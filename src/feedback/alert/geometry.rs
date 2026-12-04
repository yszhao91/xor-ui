//! 实际边界、正文与关闭按钮共用几何，避免style尺寸和命中尺寸分离。
use super::*;

pub(super) struct AlertLayout {
    pub bounds: Rect,
    pub message: Rect,
    pub description: Option<Rect>,
    pub icon: Option<Rect>,
    pub close: Option<Rect>,
    pub font_size: f32,
}

fn finite_size(value: f32) -> f32 {
    if value.is_finite() {
        value.max(0.0)
    } else {
        0.0
    }
}

impl Alert {
    pub fn get_actual_height(&self) -> f32 {
        finite_size(
            self.config
                .style
                .as_ref()
                .and_then(|style| style.height)
                .unwrap_or(self.size.1),
        )
    }

    /// 世界边界和Component布局使用同一实际宽高。
    pub fn get_world_bounds(&self) -> Rect {
        let (x, y) = self.transform.local_to_world(0.0, 0.0);
        let bounds = self.actual_bounds();
        Rect::new(x, y, bounds.width, bounds.height)
    }

    pub(super) fn actual_bounds(&self) -> Rect {
        let width = finite_size(
            self.config
                .style
                .as_ref()
                .and_then(|style| style.width)
                .unwrap_or(self.size.0),
        );
        Rect::new(0.0, 0.0, width, self.get_actual_height())
    }

    pub(super) fn alert_layout(&self) -> AlertLayout {
        let bounds = self.actual_bounds();
        let font_size = self
            .config
            .style
            .as_ref()
            .and_then(|style| style.font_size)
            .filter(|size| size.is_finite() && *size > 0.0)
            .unwrap_or(14.0)
            .min(bounds.height.max(1.0));
        let custom_padding = self
            .config
            .style
            .as_ref()
            .and_then(|style| style.padding)
            .filter(|padding| padding.is_finite());
        let px = custom_padding
            .unwrap_or(16.0)
            .max(0.0)
            .min(bounds.width / 4.0);
        let py = custom_padding
            .unwrap_or(8.0)
            .max(0.0)
            .min(bounds.height / 4.0);
        let icon_size = (font_size * 1.2).min((bounds.height - py * 2.0).max(0.0));
        let icon = (self.config.show_icon
            && bounds.width >= px * 2.0 + icon_size + 40.0
            && icon_size > 0.0)
            .then(|| Rect::new(px, (bounds.height - icon_size) * 0.5, icon_size, icon_size));
        let close =
            (self.config.closable && bounds.width >= px * 2.0 + font_size && bounds.height > 0.0)
                .then(|| {
                    Rect::new(
                        bounds.width - px - font_size,
                        (bounds.height - font_size) * 0.5,
                        font_size,
                        font_size,
                    )
                });
        let x = icon.map_or(px, |icon| icon.right() + 8.0);
        let right = close.map_or(bounds.width - px, |close| close.x - 8.0);
        let width = (right - x).max(0.0);
        let has_description = (self.config.description.is_some()
            || self.config.message.contains('\n'))
            && bounds.height >= font_size * 2.0 + py * 2.0;
        let (message, description) = if has_description {
            let row = (bounds.height - py * 2.0) * 0.5;
            (
                Rect::new(x, py, width, row),
                Some(Rect::new(x, py + row, width, row)),
            )
        } else {
            (
                Rect::new(x, py, width, (bounds.height - py * 2.0).max(0.0)),
                None,
            )
        };
        AlertLayout {
            bounds,
            message,
            description,
            icon,
            close,
            font_size,
        }
    }
}
