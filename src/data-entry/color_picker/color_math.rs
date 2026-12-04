//! RGB/HSV 与 HEX 的纯转换，不访问宿主资产或材质状态。
pub(super) fn hsv(color: [f32; 4]) -> [f32; 3] {
    let [r, g, b, _] = color;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let h = if delta <= f32::EPSILON {
        0.0
    } else if max == r {
        ((g - b) / delta).rem_euclid(6.0)
    } else if max == g {
        (b - r) / delta + 2.0
    } else {
        (r - g) / delta + 4.0
    };
    [h / 6.0, if max == 0.0 { 0.0 } else { delta / max }, max]
}
pub(super) fn rgb(h: f32, s: f32, v: f32, alpha: f32) -> [f32; 4] {
    let hue = h.rem_euclid(1.0) * 6.0;
    let chroma = v * s;
    let x = chroma * (1.0 - (hue.rem_euclid(2.0) - 1.0).abs());
    let m = v - chroma;
    let [r, g, b] = match hue as usize {
        0 => [chroma, x, 0.0],
        1 => [x, chroma, 0.0],
        2 => [0.0, chroma, x],
        3 => [0.0, x, chroma],
        4 => [x, 0.0, chroma],
        _ => [chroma, 0.0, x],
    };
    [r + m, g + m, b + m, alpha]
}
pub(crate) fn hex(color: [f32; 4]) -> String {
    format!(
        "#{:02X}{:02X}{:02X}{:02X}",
        (color[0] * 255.0).round() as u8,
        (color[1] * 255.0).round() as u8,
        (color[2] * 255.0).round() as u8,
        (color[3] * 255.0).round() as u8
    )
}
pub(crate) fn parse_hex(source: &str) -> Option<[f32; 4]> {
    let value = source.trim().trim_start_matches('#');
    if !matches!(value.len(), 6 | 8) || !value.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let mut color = [1.0; 4];
    for (i, channel) in color.iter_mut().enumerate().take(value.len() / 2) {
        *channel = u8::from_str_radix(&value[i * 2..i * 2 + 2], 16).ok()? as f32 / 255.0;
    }
    Some(color)
}
