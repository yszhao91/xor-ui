//! Unicode 分词与逻辑行边界；所有返回值均为扩展字素索引，避免拆开 emoji/组合字符。
use super::*;

pub(super) fn word(graphemes: &[String], cursor: usize) -> (usize, usize) {
    if graphemes.is_empty() {
        return (0, 0);
    }
    let target = cursor.min(graphemes.len() - 1);
    // 长多行输入只对命中逻辑行做 Unicode 分词，不为每次拖动拼接全部正文。
    let (line_start, line_end) = line(graphemes, target);
    let text = graphemes[line_start..line_end].concat();
    let mut start = line_start;
    for part in text.split_word_bounds() {
        let end = start + part.graphemes(true).count();
        if target < end {
            return (start, end);
        }
        start = end;
    }
    (0, graphemes.len())
}

pub(super) fn line(graphemes: &[String], cursor: usize) -> (usize, usize) {
    let cursor = cursor.min(graphemes.len());
    let linebreak = |g: &String| g.chars().any(|c| matches!(c, '\r' | '\n'));
    let start = graphemes[..cursor]
        .iter()
        .rposition(linebreak)
        .map_or(0, |i| i + 1);
    let end = graphemes[cursor..]
        .iter()
        .position(linebreak)
        .map_or(graphemes.len(), |i| cursor + i + 1);
    (start, end)
}
