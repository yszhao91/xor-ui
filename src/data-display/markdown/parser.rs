//! CommonMark成熟解析器到只读展示块；HTML仅按文字显示，不执行或加载。
use super::model::*;
use crate::core::font::FontTextStyle;
use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};
use std::sync::Arc;

pub(super) struct ParsedMarkdown {
    pub blocks: Vec<MarkdownBlock>,
    pub stable_cut: usize,
}

pub(super) fn parse(source: &str, base: usize) -> ParsedMarkdown {
    let mut blocks = Vec::new();
    let mut block: Option<MarkdownBlock> = None;
    let mut style = FontTextStyle::default();
    let mut styles = Vec::new();
    let mut lists: Vec<Option<u64>> = Vec::new();
    let mut quote = 0usize;
    let mut prefix = String::new();
    let mut nesting = 0usize;
    let mut last_top = 0usize;
    let mut row: Vec<Vec<MarkdownSpan>> = Vec::new();
    let mut cell: Option<Vec<MarkdownSpan>> = None;
    for (event, range) in
        Parser::new_ext(source, Options::ENABLE_TABLES | Options::ENABLE_TASKLISTS)
            .into_offset_iter()
    {
        let absolute = base + range.start..base + range.end;
        let inline_code = matches!(&event, Event::Code(_));
        let literal_html = matches!(&event, Event::Html(_) | Event::InlineHtml(_));
        match event {
            Event::Start(tag) => {
                if nesting == 0 && separated_by_blank_line(source, range.start) {
                    last_top = range.start;
                }
                nesting += 1;
                match tag {
                    Tag::Paragraph | Tag::Heading { .. } | Tag::CodeBlock(_) | Tag::Table(_) => {
                        flush(&mut blocks, &mut block);
                        let mut next = MarkdownBlock::paragraph(absolute);
                        next.quote = quote;
                        next.prefix = std::mem::take(&mut prefix);
                        next.kind = match tag {
                            Tag::Heading { level, .. } => BlockKind::Heading(level as u8),
                            Tag::CodeBlock(CodeBlockKind::Fenced(language)) => {
                                BlockKind::Code(language.into_string())
                            }
                            Tag::CodeBlock(CodeBlockKind::Indented) => {
                                BlockKind::Code(String::new())
                            }
                            Tag::Table(_) => BlockKind::Table,
                            _ => BlockKind::Paragraph,
                        };
                        block = Some(next);
                    }
                    Tag::Strong | Tag::Emphasis => {
                        styles.push(style);
                        if matches!(tag, Tag::Strong) {
                            style.bold = true;
                        } else {
                            style.italic = true;
                        }
                    }
                    Tag::List(start) => lists.push(start),
                    Tag::Item => {
                        flush(&mut blocks, &mut block);
                        prefix = format!(
                            "{}{} ",
                            "  ".repeat(lists.len().saturating_sub(1)),
                            match lists.last_mut() {
                                Some(Some(number)) => {
                                    let label = format!("{number}.");
                                    *number += 1;
                                    label
                                }
                                _ => "•".into(),
                            }
                        );
                    }
                    Tag::BlockQuote(_) => quote += 1,
                    Tag::TableHead | Tag::TableRow => row.clear(),
                    Tag::TableCell => cell = Some(Vec::new()),
                    _ => {}
                }
            }
            Event::End(tag) => {
                nesting = nesting.saturating_sub(1);
                match tag {
                    TagEnd::Strong | TagEnd::Emphasis => style = styles.pop().unwrap_or_default(),
                    TagEnd::Paragraph | TagEnd::Heading(_) | TagEnd::CodeBlock | TagEnd::Table => {
                        if let Some(block) = block.as_mut() {
                            block.source.end = absolute.end;
                        }
                        flush(&mut blocks, &mut block);
                    }
                    TagEnd::Item => flush(&mut blocks, &mut block),
                    TagEnd::List(_) => {
                        lists.pop();
                    }
                    TagEnd::BlockQuote(_) => quote = quote.saturating_sub(1),
                    TagEnd::TableCell => {
                        row.push(cell.take().unwrap_or_default());
                    }
                    TagEnd::TableHead | TagEnd::TableRow => {
                        if let Some(block) = block.as_mut() {
                            block.cells.push(std::mem::take(&mut row));
                        }
                    }
                    _ => {}
                }
            }
            Event::Text(text) | Event::Code(text) | Event::Html(text) | Event::InlineHtml(text) => {
                // Event::Code无需保留围栏；解析后的文字仍对应原文复制所用字节区间。
                let code = inline_code || literal_html;
                let current = block.get_or_insert_with(|| {
                    let mut block = MarkdownBlock::paragraph(absolute.clone());
                    block.quote = quote;
                    block.prefix = std::mem::take(&mut prefix);
                    block
                });
                current.source.end = current.source.end.max(absolute.end);
                let fenced = matches!(current.kind, BlockKind::Code(_));
                if fenced {
                    current.code_source =
                        Some(current.code_source.take().map_or(absolute.clone(), |old| {
                            old.start.min(absolute.start)..old.end.max(absolute.end)
                        }));
                }
                let mut span_style = style;
                span_style.monospace = code || fenced;
                let span = MarkdownSpan {
                    text: Arc::from(text.as_ref()),
                    style: span_style,
                    inline_code: code && !fenced,
                };
                if let Some(cell) = cell.as_mut() {
                    cell.push(span);
                } else {
                    current.spans.push(span);
                }
            }
            Event::SoftBreak | Event::HardBreak => {
                let span = MarkdownSpan {
                    text: Arc::from(if matches!(event, Event::HardBreak) {
                        "\n"
                    } else {
                        " "
                    }),
                    style,
                    inline_code: false,
                };
                if let Some(cell) = cell.as_mut() {
                    cell.push(span);
                } else if let Some(block) = block.as_mut() {
                    block.spans.push(span);
                }
            }
            Event::Rule => {
                flush(&mut blocks, &mut block);
                let mut rule = MarkdownBlock::paragraph(absolute);
                rule.kind = BlockKind::Rule;
                rule.quote = quote;
                blocks.push(rule);
                if nesting == 0 && separated_by_blank_line(source, range.start) {
                    last_top = range.start;
                }
            }
            Event::TaskListMarker(checked) => {
                // 紧凑列表没有Paragraph事件，松散列表则已创建块：沿同一prefix归属追加。
                let marker = if checked { "☑ " } else { "☐ " };
                if let Some(current) = block.as_mut() {
                    current.prefix.push_str(marker);
                } else {
                    prefix.push_str(marker);
                }
            }
            _ => {}
        }
    }
    flush(&mut blocks, &mut block);
    ParsedMarkdown {
        blocks,
        stable_cut: last_top,
    }
}

fn flush(blocks: &mut Vec<MarkdownBlock>, block: &mut Option<MarkdownBlock>) {
    if let Some(block) = block.take() {
        blocks.push(block);
    }
}

/// 顶层tag改变不代表前块已稳定：流式单个“|”仍可成为上一表格的数据行。
/// 只在空白行已明确终止前块时提交前缀；列表、引用、围栏内部不进入该边界。
fn separated_by_blank_line(source: &str, start: usize) -> bool {
    let prefix = source[..start].trim_end_matches([' ', '\t', '\r']);
    let Some(before_newline) = prefix.strip_suffix('\n') else {
        return false;
    };
    before_newline
        .rsplit('\n')
        .next()
        .is_some_and(|line| line.trim().is_empty())
}
