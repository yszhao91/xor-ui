//! 原Input构造、值与文本选区接口。
use super::*;
impl Default for Input {
    fn default() -> Self {
        Self::new(InputConfig::default())
    }
}

impl Input {
    pub fn new(config: InputConfig) -> Self {
        let text_graphemes = split_graphemes(&config.value);
        let cursor_position = text_graphemes.len();
        let width = config.style.as_ref().and_then(|s| s.width).unwrap_or(200.0);
        let height = config
            .style
            .as_ref()
            .and_then(|s| s.height)
            .unwrap_or_else(|| config.size.get_input_height());

        Self {
            component_id: Uuid::new_v4(),
            transform: ComponentTransform::new(),
            layout_props: LayoutProps::default(),
            size: (width, height),
            config,
            content_generation: 0,
            state: InputState::Normal,
            hovered: false,
            focused: false,
            cursor_position,
            selection_range: None,
            selection_anchor: None,
            ime_state: ImeState::default(),
            text_graphemes,
            text_origin_x: 0.0,
            grapheme_offsets: vec![0.0],
            cursor_world_rect: Rect::default(),
            pointer_selection_anchor: None,
            click_selection: Default::default(),
            textarea: Default::default(),
            history: Default::default(),
            context_menu: None,
            password_visible: false,
        }
    }

    pub fn with_placeholder(placeholder: impl Into<String>) -> Self {
        Self::new(InputConfig::new().placeholder(placeholder))
    }

    pub fn with_value(value: impl Into<String>) -> Self {
        Self::new(InputConfig::new().value(value))
    }

    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.set_position(x, y);
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width, height);
        self
    }

    /// 在保留输入内容、选择区和焦点状态的情况下更新尺寸。
    pub fn set_size(&mut self, width: f32, height: f32) {
        self.size = (width.max(1.0), height.max(1.0));
    }

    pub fn value(&self) -> &str {
        &self.config.value
    }

    /// 显式切换密码呈现，不改变原值、字素、选区或 Password 的编辑隔离。
    pub fn set_password_visible(&mut self, visible: bool) {
        self.password_visible = visible;
    }

    pub fn set_value(&mut self, value: impl Into<String>) {
        // 绑定值换源不能通过本地 Undo 返回上一个对象；相同值不清除输入历史。
        let value = value.into();
        if self.config.value != value {
            self.history = Default::default();
            self.click_selection = Default::default();
        }
        self.replace_content_value(value);
        self.text_graphemes = split_graphemes(&self.config.value);
        self.cursor_position = self.text_graphemes.len();
        self.clear_selection();
        self.textarea.invalidate();
    }

    /// 命名表单不能把输入法尚未提交的Enter当成文件提交。
    pub fn has_ime_preedit(&self) -> bool {
        self.ime_state
            .preedit
            .as_deref()
            .is_some_and(|p| !p.is_empty())
    }
    pub fn id(&self) -> crate::core::ComponentId {
        self.component_id
    }

    pub fn selection(&self) -> Option<(usize, usize)> {
        self.selection_range
    }

    pub fn selected_text(&self) -> Option<String> {
        self.selection_range
            .map(|(start, end)| self.text_graphemes[start..end].concat())
    }

    /// 当前插入点的字素索引；中文与组合字符不会暴露为不完整字节位置。
    pub fn caret_grapheme_index(&self) -> usize {
        self.cursor_position
    }

    /// 在现有文本所有者中替换合法字素范围，保留输入长度约束并移动真实光标。
    pub fn replace_grapheme_range(
        &mut self,
        start: usize,
        end: usize,
        text: &str,
    ) -> Result<(), &'static str> {
        if start > end || end > self.text_graphemes.len() {
            return Err("输入替换范围无效");
        }
        if self.config.read_only {
            return Err("只读输入不能替换文本");
        }
        let before = self.edit_snapshot();
        self.cursor_position = start;
        self.selection_range = (start != end).then_some((start, end));
        self.insert_text(text);
        self.record_edit(before, history::EditKind::Atomic);
        Ok(())
    }
}
