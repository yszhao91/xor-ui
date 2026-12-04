//! Alert 原公开构建与关闭接口；默认描述高度64，显式尺寸交给同源几何。
use super::*;

impl AlertStyle {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    pub fn border_radius(mut self, radius: f32) -> Self {
        self.border_radius = Some(radius);
        self
    }

    pub fn background(mut self, color: [f32; 4]) -> Self {
        self.background = Some(color);
        self
    }

    pub fn color(mut self, color: [f32; 4]) -> Self {
        self.color = Some(color);
        self
    }

    pub fn border_color(mut self, color: [f32; 4]) -> Self {
        self.border_color = Some(color);
        self
    }

    pub fn font_size(mut self, size: f32) -> Self {
        self.font_size = Some(size);
        self
    }
}

impl AlertConfig {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            ..Default::default()
        }
    }

    pub fn message(mut self, message: impl Into<String>) -> Self {
        self.message = message.into();
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn semantic_type(mut self, semantic_type: SemanticType) -> Self {
        self.semantic_type = semantic_type;
        self
    }

    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    pub fn show_icon(mut self, show_icon: bool) -> Self {
        self.show_icon = show_icon;
        self
    }

    pub fn banner(mut self, banner: bool) -> Self {
        self.banner = banner;
        self
    }

    pub fn style(mut self, style: AlertStyle) -> Self {
        self.style = Some(style);
        self
    }
}

impl Alert {
    pub fn new(config: AlertConfig) -> Self {
        let size = (
            400.0,
            if config.description.is_some() {
                64.0
            } else {
                48.0
            },
        );
        Self {
            transform: ComponentTransform::new(),
            layout_props: LayoutProps::default(),
            size,
            config,
            closed: false,
            hovered: false,
        }
    }

    pub fn success(message: impl Into<String>) -> Self {
        Self::new(AlertConfig::new(message).semantic_type(SemanticType::Success))
    }

    pub fn info(message: impl Into<String>) -> Self {
        Self::new(AlertConfig::new(message).semantic_type(SemanticType::Info))
    }

    pub fn warning(message: impl Into<String>) -> Self {
        Self::new(AlertConfig::new(message).semantic_type(SemanticType::Warning))
    }

    pub fn error(message: impl Into<String>) -> Self {
        Self::new(AlertConfig::new(message).semantic_type(SemanticType::Error))
    }

    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.set_position(x, y);
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width, height);
        self
    }

    pub fn close(&mut self) {
        self.closed = true;
    }

    pub fn is_closed(&self) -> bool {
        self.closed
    }
}
