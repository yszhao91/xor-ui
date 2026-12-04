//! 稳定前缀复用、有界流式尾片；长未完成段落只追加预览，terminal仅确定一次尾部。
use super::{layout, model::*, parser, wrap};
use crate::core::UIRenderContext;
use std::{
    collections::hash_map::DefaultHasher,
    hash::{Hash, Hasher},
    rc::Rc,
    sync::Arc,
};

const TAIL_PARSE_LIMIT: usize = 16 * 1024;
const PREVIEW_SLICE: usize = 8 * 1024;

#[derive(Debug, Clone, Copy, Default)]
pub struct MarkdownStats {
    pub reflow_count: usize,
    pub last_parsed_bytes: usize,
    pub last_shaped_bytes: usize,
    /// 本次安全前缀校验扫描量；显式append契约入口为零。
    pub last_scanned_bytes: usize,
    pub cached_chunks: usize,
}

#[derive(Debug, Clone, Default)]
pub struct MarkdownCache {
    style: MarkdownStyle,
    layout: MarkdownLayout,
    key: Option<(u64, u32, u32, usize, bool)>,
    source_len: usize,
    source_hash: Option<u64>,
    stable_end: usize,
    stable_chunks: usize,
    large_preview: bool,
    stats: MarkdownStats,
}

impl MarkdownCache {
    pub fn with_style(style: MarkdownStyle) -> Self {
        let mut cache = Self::default();
        cache.set_style(style);
        cache
    }
    pub fn set_style(&mut self, style: MarkdownStyle) {
        let style = normalized(style);
        if style != self.style {
            self.style = style;
            self.key = None;
            self.stable_end = 0;
            self.stable_chunks = 0;
            self.layout.chunks.clear();
            self.large_preview = false;
        }
    }
    pub fn stats(&self) -> MarkdownStats {
        self.stats
    }
    pub fn layout(&self) -> Option<&MarkdownLayout> {
        self.key.as_ref().map(|_| &self.layout)
    }

    /// source是调用方原文；revision须在内容改变时增加。主题颜色不缓存，DPI/字体/宽度均参与布局身份。
    pub fn update(
        &mut self,
        ctx: &UIRenderContext,
        source: &str,
        revision: u64,
        width: f32,
        complete: bool,
    ) -> &MarkdownLayout {
        self.update_impl(ctx, source, revision, width, complete, false)
    }

    /// 调用方保证相同文档旧UTF-8前缀完全不变；追加及最终完成无需再次扫描全文。
    /// 允许替换的文档必须使用update，禁止以该入口掩盖原文修改。
    pub fn update_append(
        &mut self,
        ctx: &UIRenderContext,
        source: &str,
        revision: u64,
        width: f32,
        complete: bool,
    ) -> &MarkdownLayout {
        self.update_impl(ctx, source, revision, width, complete, true)
    }

    fn update_impl(
        &mut self,
        ctx: &UIRenderContext,
        source: &str,
        revision: u64,
        width: f32,
        complete: bool,
        append_only: bool,
    ) -> &MarkdownLayout {
        let width = if width.is_finite() {
            width.max(8.0).min(self.style.maximum_readable_width)
        } else {
            self.style.maximum_readable_width
        };
        let fonts = ctx
            .text_renderer
            .font_system
            .as_ref()
            .map_or(0, |fonts| Rc::as_ptr(fonts) as usize);
        let key = (
            revision,
            width.to_bits(),
            ctx.scale_factor.to_bits(),
            fonts,
            complete,
        );
        if self.key == Some(key) {
            return &self.layout;
        }
        self.stats.last_scanned_bytes = 0;
        let eligible = self
            .key
            .is_some_and(|old| old.1 == key.1 && old.2 == key.2 && old.3 == key.3 && !old.4)
            && source.len() >= self.source_len
            && source.is_char_boundary(self.source_len);
        let append = eligible
            && (append_only
                || self.source_hash.is_some_and(|hash| {
                    self.stats.last_scanned_bytes += self.source_len;
                    digest(&source[..self.source_len]) == hash
                }));
        if !append {
            self.layout.chunks.clear();
            self.stable_end = 0;
            self.stable_chunks = 0;
            self.large_preview = false;
        }
        self.stats.reflow_count += 1;
        self.stats.last_parsed_bytes = 0;
        self.stats.last_shaped_bytes = 0;
        let pending = source.len() - self.stable_end;
        if complete || pending <= TAIL_PARSE_LIMIT {
            self.layout.chunks.truncate(self.stable_chunks);
            let parsed = parser::parse(&source[self.stable_end..], self.stable_end);
            self.stats.last_parsed_bytes = pending;
            let cut = if complete {
                source.len()
            } else {
                self.stable_end + parsed.stable_cut
            };
            let stable = parsed
                .blocks
                .partition_point(|block| block.source.end <= cut);
            if cut > self.stable_end {
                self.commit(ctx, &parsed.blocks[..stable], self.stable_end..cut, width);
                self.stable_end = cut;
            }
            if !complete {
                self.add(
                    ctx,
                    &parsed.blocks[stable..],
                    self.stable_end..source.len(),
                    width,
                );
            }
            self.large_preview = false;
        } else {
            if !self.large_preview {
                self.layout.chunks.truncate(self.stable_chunks);
                let head_end = wrap::boundary(source, self.stable_end, TAIL_PARSE_LIMIT);
                let parsed = parser::parse(&source[self.stable_end..head_end], self.stable_end);
                self.stats.last_parsed_bytes = head_end - self.stable_end;
                let cut = self.stable_end + parsed.stable_cut;
                let stable = parsed
                    .blocks
                    .partition_point(|block| block.source.end <= cut);
                if cut > self.stable_end {
                    self.commit(ctx, &parsed.blocks[..stable], self.stable_end..cut, width);
                    self.stable_end = cut;
                }
            }
            // 复用所有已画好的预览片，只重排最后8KiB加本次增量。原始未闭合语法保持可读文字。
            let start = if self.large_preview && self.layout.chunks.len() > self.stable_chunks {
                self.layout
                    .chunks
                    .pop()
                    .map_or(self.stable_end, |chunk| chunk.source.start)
            } else {
                self.stable_end
            };
            let mut offset = start;
            while offset < source.len() {
                let end = wrap::boundary(source, offset, PREVIEW_SLICE);
                let mut block = MarkdownBlock::paragraph(offset..end);
                block.continuation = offset > self.stable_end;
                block.spans.push(MarkdownSpan {
                    text: Arc::from(&source[offset..end]),
                    style: Default::default(),
                    inline_code: false,
                });
                self.add(ctx, &[block], offset..end, width);
                offset = end;
            }
            self.large_preview = true;
        }
        self.source_len = source.len();
        self.source_hash = if append_only {
            None
        } else {
            self.stats.last_scanned_bytes += source.len();
            Some(digest(source))
        };
        self.key = Some(key);
        self.stats.cached_chunks = self.layout.chunks.len();
        &self.layout
    }

    fn add(
        &mut self,
        ctx: &UIRenderContext,
        blocks: &[MarkdownBlock],
        range: std::ops::Range<usize>,
        width: f32,
    ) {
        if blocks.is_empty() {
            return;
        }
        let (chunk, bytes) =
            layout::build(ctx, blocks, range, self.layout.height(), width, self.style);
        self.stats.last_shaped_bytes += bytes;
        self.layout.chunks.push(chunk);
    }
    fn commit(
        &mut self,
        ctx: &UIRenderContext,
        blocks: &[MarkdownBlock],
        range: std::ops::Range<usize>,
        width: f32,
    ) {
        self.add(ctx, blocks, range, width);
        self.stable_chunks = self.layout.chunks.len();
    }
}

fn digest(source: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    source.hash(&mut hasher);
    hasher.finish()
}
fn normalized(style: MarkdownStyle) -> MarkdownStyle {
    let fallback = MarkdownStyle::default();
    let valid = |value: f32, default: f32, min: f32, max: f32| {
        if value.is_finite() {
            value.clamp(min, max)
        } else {
            default
        }
    };
    MarkdownStyle {
        font_size: valid(style.font_size, fallback.font_size, 8.0, 96.0),
        code_font_size: valid(style.code_font_size, fallback.code_font_size, 8.0, 96.0),
        line_height: valid(style.line_height, fallback.line_height, 12.0, 160.0),
        block_gap: valid(style.block_gap, fallback.block_gap, 0.0, 64.0),
        maximum_readable_width: valid(
            style.maximum_readable_width,
            fallback.maximum_readable_width,
            64.0,
            2000.0,
        ),
    }
}
