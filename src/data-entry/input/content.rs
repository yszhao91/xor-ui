//! 原Input内容写入唯一接点；鼠标/焦点/选区不能制造内容变化证据。
use super::Input;
impl Input {
    /// 仅检测本次原Input调用是否真实写过不同内容，不替代文档修订/作者身份。
    pub(crate) fn content_generation(&self) -> u64 {
        self.content_generation
    }
    /// 所有原值写入复用此点；不复制正文或改变原历史/IME/公开绑定API。
    pub(super) fn replace_content_value(&mut self, value: String) {
        if self.config.value != value {
            self.content_generation = self.content_generation.wrapping_add(1);
        }
        self.config.value = value;
    }
}

#[cfg(test)]
#[path = "content/tests.rs"]
mod tests;
