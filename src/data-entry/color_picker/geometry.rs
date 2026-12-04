//! 控件和弹层使用同一逻辑坐标；弹层靠窗口边界翻转，布局只报告触发控件。
use super::*;
impl ColorPicker {
    pub(super) fn control_height(&self) -> f32 {
        self.size.1.max(28.0)
    }
    pub(super) fn control_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.control_height())
    }
    pub(super) fn preset_count(&self) -> usize {
        self.config.presets.len()
    }
    pub(super) fn swatch_columns(&self) -> usize {
        let width = self
            .popup_viewport
            .map_or(POPUP_WIDTH, |(w, _)| POPUP_WIDTH.min((w - 8.0).max(1.0)));
        (((width - POPUP_PADDING * 2.0 + SWATCH_GAP) / (SWATCH_SIZE + SWATCH_GAP)).floor() as usize)
            .clamp(1, SWATCH_COLUMNS)
    }
    fn spectrum_height(&self) -> f32 {
        self.popup_viewport
            .map_or(120.0, |(_, h)| (h - 8.0 - 234.0).clamp(32.0, 120.0))
    }
    fn compact_delta(&self) -> f32 {
        120.0 - self.spectrum_height()
    }
    fn visible_swatch_rows(&self) -> usize {
        let natural = self.preset_count().div_ceil(self.swatch_columns());
        let base = 354.0 - self.compact_delta();
        natural.min(self.popup_viewport.map_or(natural, |(_, h)| {
            ((h - 8.0 - base).max(0.0) / (SWATCH_SIZE + SWATCH_GAP)).floor() as usize
        }))
    }
    pub(super) fn visible_preset_count(&self) -> usize {
        self.preset_count()
            .min(self.visible_swatch_rows() * self.swatch_columns())
    }
    pub(super) fn popup_height(&self) -> f32 {
        354.0 - self.compact_delta()
            + self.visible_swatch_rows() as f32 * (SWATCH_SIZE + SWATCH_GAP)
    }
    /// 设置逻辑视口，嵌入宿主可在首次渲染前提供窗口尺寸。
    pub fn set_popup_viewport(&mut self, width: f32, height: f32) {
        self.popup_viewport = Some((width, height));
    }
    pub(super) fn popup_bounds(&self) -> Rect {
        let Some((w, h)) = self.popup_viewport else {
            return Rect::new(
                0.0,
                self.control_height() + POPUP_GAP,
                POPUP_WIDTH,
                self.popup_height(),
            );
        };
        let control = self.transform.local_rect_to_world(self.control_bounds());
        let (ox, oy) = self.transform.local_to_world(0.0, 0.0);
        let width = POPUP_WIDTH.min((w - 8.0).max(1.0));
        let height = self.popup_height();
        let y = if control.bottom() + POPUP_GAP + height <= h - 4.0 {
            control.bottom() + POPUP_GAP
        } else {
            (control.y - POPUP_GAP - height).max(4.0)
        };
        Rect::new(
            control.x.clamp(4.0, (w - width - 4.0).max(4.0)) - ox,
            y - oy,
            width,
            height,
        )
    }
    pub(super) fn spectrum_rect(&self, target: ColorPickerTarget) -> Rect {
        let p = self.popup_bounds();
        let x = p.x + POPUP_PADDING;
        let width = p.width - POPUP_PADDING * 2.0;
        match target {
            ColorPickerTarget::SaturationValue => {
                Rect::new(x, p.y + 44.0, width, self.spectrum_height())
            }
            ColorPickerTarget::Hue => Rect::new(x, p.y + 176.0 - self.compact_delta(), width, 14.0),
            ColorPickerTarget::Alpha => {
                Rect::new(x, p.y + 202.0 - self.compact_delta(), width, 14.0)
            }
            _ => Rect::default(),
        }
    }
    pub(super) fn field_rect(&self, index: usize) -> Rect {
        let p = self.popup_bounds();
        let width = p.width - POPUP_PADDING * 2.0;
        if index == 0 {
            Rect::new(
                p.x + POPUP_PADDING,
                p.y + 228.0 - self.compact_delta(),
                width,
                28.0,
            )
        } else {
            let w = (width - 18.0) / 4.0;
            Rect::new(
                p.x + POPUP_PADDING + (index - 1) as f32 * (w + 6.0),
                p.y + 274.0 - self.compact_delta(),
                w,
                28.0,
            )
        }
    }
    pub(super) fn swatch_rect(&self, index: usize) -> Rect {
        let p = self.popup_bounds();
        Rect::new(
            p.x + POPUP_PADDING
                + (index % self.swatch_columns()) as f32 * (SWATCH_SIZE + SWATCH_GAP),
            p.y + 312.0 - self.compact_delta()
                + (index / self.swatch_columns()) as f32 * (SWATCH_SIZE + SWATCH_GAP),
            SWATCH_SIZE,
            SWATCH_SIZE,
        )
    }
    pub(super) fn button_rect(&self, confirm: bool) -> Rect {
        let p = self.popup_bounds();
        let width = (p.width - POPUP_PADDING * 2.0 - 8.0) / 2.0;
        Rect::new(
            p.x + POPUP_PADDING + if confirm { width + 8.0 } else { 0.0 },
            p.bottom() - 34.0,
            width,
            26.0,
        )
    }
    pub(crate) fn popup_contains_world_point(&self, point: Point) -> bool {
        self.is_open
            && self
                .transform
                .local_rect_to_world(self.popup_bounds())
                .contains(point)
    }
    /// 当前弹层的真实世界坐标，用于宿主定位和可访问性，不影响控件布局尺寸。
    pub fn popup_world_rect(&self) -> Rect {
        self.transform.local_rect_to_world(self.popup_bounds())
    }
    pub(super) fn target_at(&self, point: Point) -> Option<ColorPickerTarget> {
        if self.control_bounds().contains(point) {
            return Some(ColorPickerTarget::Control);
        }
        if !self.is_open {
            return None;
        }
        for target in [
            ColorPickerTarget::SaturationValue,
            ColorPickerTarget::Hue,
            ColorPickerTarget::Alpha,
        ] {
            if (target != ColorPickerTarget::Alpha || self.config.show_alpha)
                && self.spectrum_rect(target).contains(point)
            {
                return Some(target);
            }
        }
        if self.button_rect(true).contains(point) {
            return Some(ColorPickerTarget::Confirm);
        }
        if self.button_rect(false).contains(point) {
            return Some(ColorPickerTarget::Cancel);
        }
        (0..self.visible_preset_count())
            .find(|i| self.swatch_rect(*i).contains(point))
            .map(ColorPickerTarget::Swatch)
    }
    pub(super) fn overlay_bounds(&self) -> Rect {
        let c = self.control_bounds();
        let p = self.popup_bounds();
        let x = c.x.min(p.x);
        let y = c.y.min(p.y);
        self.transform.local_rect_to_world(Rect::new(
            x,
            y,
            c.right().max(p.right()) - x,
            c.bottom().max(p.bottom()) - y,
        ))
    }
}
