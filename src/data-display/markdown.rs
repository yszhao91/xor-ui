//! 通用Markdown只读展示：原文、滚动与剪贴板执行始终归调用方。
mod cache;
mod layout;
mod model;
mod parser;
mod rendering;
mod selection;
#[cfg(test)]
mod tests;
mod wrap;

pub use cache::{MarkdownCache, MarkdownStats};
pub use model::{MarkdownCopyTarget, MarkdownLayout, MarkdownStyle};
pub use selection::MarkdownSelection;
