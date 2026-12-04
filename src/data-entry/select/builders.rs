//! 原Select的builders职责；沿用唯一选择与弹层状态。
use super::*;

impl Select {
    pub fn new(config: SelectConfig) -> Self {
        let height = config.size.select_height();
        let state = if config.disabled {
            SelectState::Disabled
        } else {
            SelectState::Normal
        };

        Self {
            config,
            borderless: false,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (DEFAULT_WIDTH, height),
            state,
            is_open: false,
            selected_indices: Vec::new(),
            hovered_index: None,
            search_text: String::new(),
            component_id: Uuid::new_v4(),
            overlay: OverlayController::new(),
            popup_viewport: None,
            popup_scroll_row: 0,
        }
    }

    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.local_transform = Transform2D::translate(x, y);
        self.transform.mark_dirty();
        self
    }

    /// 平面工具区保留悬停和键盘焦点，选择/弹层逻辑仍由本Select持有。
    pub fn set_borderless(&mut self, value: bool) {
        self.borderless = value;
    }

    pub fn id(&self) -> crate::core::ComponentId {
        self.component_id
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width.max(0.0), height.max(0.0));
        self
    }

    pub fn value(mut self, value: impl AsRef<str>) -> Self {
        self.set_value(value);
        self
    }

    pub fn values<I, S>(mut self, values: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        self.set_values(values);
        self
    }

    pub fn open(mut self, is_open: bool) -> Self {
        self.is_open = is_open && !self.config.disabled;
        if self.is_open {
            self.state = SelectState::Focus;
        }
        self
    }
}
