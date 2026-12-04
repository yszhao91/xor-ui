//! 解析、布局和复制命中的派生数据，不持有另一份完整原始文档。
use crate::core::{Point, Rect, font::FontTextStyle};
use std::{ops::Range, sync::Arc};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MarkdownStyle {
    pub font_size: f32,
    pub code_font_size: f32,
    pub line_height: f32,
    pub block_gap: f32,
    pub maximum_readable_width: f32,
}
impl Default for MarkdownStyle {
    fn default() -> Self {
        Self {
            font_size: 14.0,
            code_font_size: 12.5,
            line_height: 20.0,
            block_gap: 8.0,
            maximum_readable_width: 760.0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct MarkdownCopyTarget {
    pub bounds: Rect,
    pub source_range: Range<usize>,
}

#[derive(Debug, Clone, Default)]
pub struct MarkdownLayout {
    pub(super) chunks: Vec<Arc<MarkdownChunk>>,
}
impl MarkdownLayout {
    pub fn height(&self) -> f32 {
        self.chunks
            .last()
            .map_or(0.0, |chunk| chunk.y + chunk.height)
    }
    /// 命中坐标和origin均使用调用方同一逻辑空间，不产生剪贴板或命令副作用。
    pub fn code_copy_target(&self, point: Point, origin: Point) -> Option<MarkdownCopyTarget> {
        let local = Point::new(point.x - origin.x, point.y - origin.y);
        self.chunks.iter().find_map(|chunk| {
            chunk
                .copies
                .iter()
                .find(|target| target.bounds.contains(local))
                .map(|target| MarkdownCopyTarget {
                    bounds: Rect::new(
                        target.bounds.x + origin.x,
                        target.bounds.y + origin.y,
                        target.bounds.width,
                        target.bounds.height,
                    ),
                    source_range: target.source_range.clone(),
                })
        })
    }
}

#[derive(Debug, Clone)]
pub(super) struct MarkdownChunk {
    pub source: Range<usize>,
    pub y: f32,
    pub height: f32,
    pub runs: Vec<MarkdownRun>,
    pub surfaces: Vec<MarkdownSurface>,
    pub copies: Vec<MarkdownCopyTarget>,
}
#[derive(Debug, Clone)]
pub(super) struct MarkdownRun {
    pub text: Arc<str>,
    pub range: Range<usize>,
    pub bounds: Rect,
    pub size: f32,
    pub style: FontTextStyle,
    pub inline_code: bool,
    /// 已整形簇的UTF-8边界及逻辑水平推进，鼠标命中不重复整形。
    pub carets: Vec<(usize, f32)>,
    pub block_start: bool,
}
#[derive(Debug, Clone)]
pub(super) struct MarkdownSurface {
    pub bounds: Rect,
    pub kind: SurfaceKind,
}
#[derive(Debug, Clone, Copy)]
pub(super) enum SurfaceKind {
    Code,
    Quote,
    TableHeader,
    TableCell,
    Rule,
}
#[derive(Debug, Clone)]
pub(super) enum BlockKind {
    Paragraph,
    Heading(u8),
    Code(String),
    Table,
    Rule,
}
#[derive(Debug, Clone)]
pub(super) struct MarkdownSpan {
    pub text: Arc<str>,
    pub style: FontTextStyle,
    pub inline_code: bool,
}
#[derive(Debug, Clone)]
pub(super) struct MarkdownBlock {
    /// 大流式段落的预览分片仍属于同一逻辑段落。
    pub continuation: bool,
    pub kind: BlockKind,
    pub source: Range<usize>,
    pub spans: Vec<MarkdownSpan>,
    pub prefix: String,
    pub quote: usize,
    pub cells: Vec<Vec<Vec<MarkdownSpan>>>,
    pub code_source: Option<Range<usize>>,
}
impl MarkdownBlock {
    pub fn paragraph(source: Range<usize>) -> Self {
        Self {
            continuation: false,
            kind: BlockKind::Paragraph,
            source,
            spans: Vec::new(),
            prefix: String::new(),
            quote: 0,
            cells: Vec::new(),
            code_source: None,
        }
    }
}
