//! 只在复制时从原作者读取 UTF-16 行列范围；拖选不复制正文，混合换行也不偏移。
#[derive(Debug, PartialEq, Eq)]
pub(super) enum SelectionError {
    Invalid,
    TooLarge,
}

pub(super) fn text(
    source: &str,
    ranges: &[[u32; 4]],
    eol: &str,
    line_copy: bool,
) -> Result<String, SelectionError> {
    use SelectionError::*;
    let ranges: Vec<_> = ranges
        .iter()
        .filter(|r| line_copy || (r[0], r[1]) != (r[2], r[3]))
        .collect();
    let mut points = Vec::with_capacity(ranges.len() * 2);
    for r in &ranges {
        if r.contains(&0) || (r[0], r[1]) > (r[2], r[3]) {
            return Err(Invalid);
        }
        points.extend([(r[0], r[1]), (r[2], r[3])]);
    }
    points.sort_unstable();
    points.dedup();
    let mut offsets = Vec::with_capacity(points.len());
    let mut chars = source.char_indices().peekable();
    let (mut line, mut column, mut offset) = (1u32, 1u32, 0usize);
    for &(wanted_line, wanted_column) in &points {
        while (line, column) < (wanted_line, wanted_column) {
            let (at, ch) = chars.next().ok_or(Invalid)?;
            offset = at + ch.len_utf8();
            if ch == '\r' || ch == '\n' {
                if ch == '\r' && chars.peek().is_some_and(|(_, c)| *c == '\n') {
                    offset = chars.next().ok_or(Invalid)?.0 + 1;
                }
                line = line.checked_add(1).ok_or(Invalid)?;
                column = 1;
            } else {
                column = column.checked_add(ch.len_utf16() as u32).ok_or(Invalid)?;
            }
        }
        if (line, column) != (wanted_line, wanted_column) {
            return Err(Invalid);
        }
        offsets.push(offset);
    }
    let mut result = String::new();
    for (index, range) in ranges.iter().enumerate() {
        let start = offsets[points
            .binary_search(&(range[0], range[1]))
            .map_err(|_| Invalid)?];
        let end = offsets[points
            .binary_search(&(range[2], range[3]))
            .map_err(|_| Invalid)?];
        if index > 0 && !line_copy {
            result.push_str(eol);
        }
        let mut chars = source[start..end].chars().peekable();
        while let Some(ch) = chars.next() {
            if ch == '\r' || ch == '\n' {
                if ch == '\r' && chars.peek() == Some(&'\n') {
                    chars.next();
                }
                result.push_str(eol);
            } else {
                result.push(ch);
            }
            if result.len() > 2 * 1024 * 1024 {
                return Err(TooLarge);
            }
        }
        if line_copy {
            result.push_str(eol);
        }
        if result.len() > 2 * 1024 * 1024 {
            return Err(TooLarge);
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn utf16_ranges_preserve_unicode_direction_order_and_model_newlines() {
        let source = "A🧩中\r\n第二\n末\r尾";
        assert_eq!(
            text(source, &[[1, 2, 1, 4], [2, 1, 2, 3]], "\n", false).unwrap(),
            "🧩\n第二"
        );
        assert_eq!(
            text(source, &[[2, 1, 4, 2]], "\r\n", false).unwrap(),
            "第二\r\n末\r\n尾"
        );
        assert_eq!(
            text(source, &[[4, 1, 4, 2], [1, 1, 1, 2]], "\n", false).unwrap(),
            "尾\nA"
        );
        assert_eq!(
            text(source, &[[1, 3, 1, 4]], "\n", false),
            Err(SelectionError::Invalid)
        );
        assert_eq!(
            text(source, &[[1, 1, 1, 7]], "\n", false),
            Err(SelectionError::Invalid)
        );
        assert_eq!(
            text(source, &[[0, 1, 1, 2]], "\n", false),
            Err(SelectionError::Invalid)
        );
        assert_eq!(text(source, &[[4, 1, 4, 2]], "\n", true).unwrap(), "尾\n");
    }
}
