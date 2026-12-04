//! 原颜色构造及公开值接口，不增加第二套颜色状态。
use super::*;
impl ColorPicker {
    pub fn new(config: ColorPickerConfig) -> Self {
        let state = if config.disabled {
            ColorPickerState::Disabled
        } else {
            ColorPickerState::Normal
        };
        let selected_swatch = Self::match_preset(&config.presets, config.color);
        let mut picker = Self {
            config,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (DEFAULT_WIDTH, CONTROL_HEIGHT),
            is_open: false,
            state,
            hovered_target: None,
            pressed_target: None,
            selected_swatch,
            changed_color: None,
            overlay: OverlayController::new(),
            fields: std::array::from_fn(|_| crate::Input::default()),
            result: None,
            drag: None,
            popup_viewport: None,
            hue: 0.0,
            original_color: None,
        };
        picker.hue = color_math::hsv(picker.config.color)[0];
        let focus = std::iter::once(picker.overlay.owner())
            .chain(picker.fields.iter().map(crate::Input::id))
            .collect();
        picker.overlay = picker
            .overlay
            .modal(focus)
            .close_on_tab(false)
            .close_on_window_blur(true);
        picker.sync_fields(None);
        picker
    }

    pub fn color(color: [f32; 4]) -> Self {
        Self::new(ColorPickerConfig::new(color))
    }

    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.local_transform = Transform2D::translate(x, y);
        self.transform.mark_dirty();
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width.max(120.0), height.max(28.0));
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.is_open = open && !self.config.disabled;
        if self.is_open {
            self.state = ColorPickerState::Focus;
            self.original_color = Some(self.config.color);
        }
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.config.disabled = disabled;
        self.state = if disabled {
            self.is_open = false;
            ColorPickerState::Disabled
        } else {
            ColorPickerState::Normal
        };
        self
    }

    pub fn show_alpha(mut self, show_alpha: bool) -> Self {
        self.config.show_alpha = show_alpha;
        self
    }

    pub fn presets(mut self, presets: impl IntoIterator<Item = [f32; 4]>) -> Self {
        self.config.presets = presets.into_iter().collect();
        self.selected_swatch = Self::match_preset(&self.config.presets, self.config.color);
        self
    }

    pub fn value(&self) -> [f32; 4] {
        self.config.color
    }

    pub fn selected_swatch(&self) -> Option<usize> {
        self.selected_swatch
    }

    pub fn hovered_swatch(&self) -> Option<usize> {
        match self.hovered_target {
            Some(ColorPickerTarget::Swatch(index)) => Some(index),
            _ => None,
        }
    }

    pub fn changed_color(&self) -> Option<[f32; 4]> {
        self.changed_color
    }

    pub fn take_changed_color(&mut self) -> Option<[f32; 4]> {
        self.changed_color.take()
    }

    /// 消费明确确认或取消，打开弹层本身不产生结果。
    pub fn take_result(&mut self) -> Option<ColorPickerResult> {
        self.result.take()
    }

    pub fn set_color(&mut self, color: [f32; 4]) {
        self.config.color = Self::normalize_color(color);
        let hsv = color_math::hsv(self.config.color);
        if hsv[1] > 0.0 && hsv[2] > 0.0 {
            self.hue = hsv[0];
        }
        self.selected_swatch = Self::match_preset(&self.config.presets, self.config.color);
        self.changed_color = Some(self.config.color);
        self.sync_fields(None);
    }

    pub(super) fn normalize_color(color: [f32; 4]) -> [f32; 4] {
        [
            color[0].clamp(0.0, 1.0),
            color[1].clamp(0.0, 1.0),
            color[2].clamp(0.0, 1.0),
            color[3].clamp(0.0, 1.0),
        ]
    }

    pub(super) fn match_preset(presets: &[[f32; 4]], color: [f32; 4]) -> Option<usize> {
        presets.iter().position(|preset| {
            preset
                .iter()
                .zip(color.iter())
                .all(|(a, b)| (*a - *b).abs() <= 0.001)
        })
    }
}
