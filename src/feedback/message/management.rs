//! 原所有者的management职责；复用同一模型和执行合同。
use super::*;

/// 消息管理器（管理多个消息实例）
pub struct MessageManager {
    /// 消息列表
    pub(super) messages: Vec<Message>,
    /// 最大显示数量
    pub(super) max_count: usize,
}

impl MessageManager {
    /// 创建新的消息管理器
    pub fn new() -> Self {
        Self {
            messages: Vec::new(),
            max_count: 3, // 默认最多显示 3 条
        }
    }

    /// 设置最大显示数量
    pub fn set_max_count(&mut self, max_count: usize) {
        self.max_count = max_count;
    }

    /// 添加消息
    pub fn add(&mut self, message: Message) {
        // 如果超过最大数量，移除最早的消息
        if self.messages.len() >= self.max_count {
            self.messages.remove(0);
        }
        self.messages.push(message);
    }

    /// 显示信息提示
    pub fn info(&mut self, content: impl Into<String>) {
        self.add(Message::info(content));
    }

    /// 显示成功提示
    pub fn success(&mut self, content: impl Into<String>) {
        self.add(Message::success(content));
    }

    /// 显示警告提示
    pub fn warning(&mut self, content: impl Into<String>) {
        self.add(Message::warning(content));
    }

    /// 显示错误提示
    pub fn error(&mut self, content: impl Into<String>) {
        self.add(Message::error(content));
    }

    /// 显示加载提示
    pub fn loading(&mut self, content: impl Into<String>) {
        self.add(Message::loading(content));
    }

    /// 更新所有消息
    pub fn update(&mut self, delta_time: f32) {
        // 更新所有消息
        for message in &mut self.messages {
            message.update(delta_time);
        }

        // 移除已关闭的消息
        self.messages.retain(|m| !m.is_closed());
    }

    /// 渲染所有消息
    pub fn render(&mut self, ctx: &mut UIRenderContext) {
        let mut y_offset = 0.0;
        let message_gap = 8.0;

        for message in &mut self.messages {
            message.place_in_stack(ctx, y_offset);
            Component::render(message, ctx);
            y_offset += message.size.1 + message_gap;
        }
    }

    /// 清除所有消息
    pub fn clear(&mut self) {
        self.messages.clear();
    }

    /// 获取消息数量
    pub fn count(&self) -> usize {
        self.messages.len()
    }
}

impl Default for MessageManager {
    fn default() -> Self {
        Self::new()
    }
}
