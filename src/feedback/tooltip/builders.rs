//! 提示框创建与原公开链式配置。
use super::*;

impl Tooltip {
    pub fn new(label: impl Into<String>, title: impl Into<String>) -> Self {
        Self::with_config(
            label,
            TooltipConfig {
                title: title.into(),
                ..TooltipConfig::default()
            },
        )
    }

    pub fn with_config(label: impl Into<String>, config: TooltipConfig) -> Self {
        Self {
            config,
            label: label.into(),
            transform: ComponentTransform::new(),
            layout_props: LayoutProps::default(),
            size: (DEFAULT_TRIGGER_WIDTH, DEFAULT_TRIGGER_HEIGHT),
            open: false,
            multiline: None,
            multiline_layout: None,
            trigger_hovered: false,
            trigger_pressed: false,
            viewport: None,
            fonts: crate::core::FontSystem::shared().ok(),
            overlay: OverlayController::new()
                .z_index(RenderLayer::TOOLTIP.z_index())
                .blocks_input_below(false),
        }
    }

    /// 显式按完整字素换行；最多64行/16KiB源，超出末行明确省略，极小窗口停画。
    /// 不启用时保持原单行；不新增延迟/复制入口或UAX14单词断行承诺。
    pub fn multiline(mut self, max_width: f32, max_lines: usize) -> Self {
        self.multiline = Some(multiline::MultilineOptions {
            max_width,
            max_lines,
        });
        self.multiline_layout = None;
        self
    }

    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.set_position(x, y);
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width, height);
        self
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.config.id = id.into();
        self
    }

    pub fn placement(mut self, placement: TooltipPlacement) -> Self {
        self.config.placement = placement;
        self
    }

    pub fn trigger(mut self, trigger: TooltipTrigger) -> Self {
        self.config.trigger = trigger;
        self
    }

    pub fn show_trigger(mut self, show_trigger: bool) -> Self {
        self.config.show_trigger = show_trigger;
        self
    }

    pub fn popup_only(mut self) -> Self {
        self.config.show_trigger = false;
        self
    }

    pub fn set_open(&mut self, open: bool) {
        self.open = open && !self.config.title.is_empty();
        self.trigger_pressed = self.open;
    }

    pub fn is_open(&self) -> bool {
        self.open
    }
}
