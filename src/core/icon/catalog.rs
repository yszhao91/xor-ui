//! 内嵌完整图标库；按名称查询，栅格化继续复用原图标缓存。
use once_cell::sync::Lazy;
use std::collections::BTreeMap;
type SvgCatalog = BTreeMap<String, String>;
static CODICONS: Lazy<SvgCatalog> = Lazy::new(|| {
    serde_json::from_str(include_str!("../../../icons/vendor/codicons.json"))
        .expect("固定Codicons资源有效")
});
static MATERIAL: Lazy<SvgCatalog> = Lazy::new(|| {
    serde_json::from_str(include_str!("../../../icons/vendor/material.json"))
        .expect("固定Material资源有效")
});
/// 已内嵌的图标集；不依赖安装目录或在线字体。
pub fn builtin_icon_names(set: &str) -> Vec<&'static str> {
    catalog(set)
        .map(|c| c.keys().map(String::as_str).collect())
        .unwrap_or_default()
}
fn catalog(set: &str) -> Option<&'static SvgCatalog> {
    match set {
        "codicon" => Some(&CODICONS),
        "material" => Some(&MATERIAL),
        _ => None,
    }
}
pub(super) fn svg(key: &str) -> Option<&'static str> {
    let (set, name) = key.split_once(':')?;
    catalog(set)?.get(name).map(String::as_str)
}
/// 检查真实资源，未知键不以问号回退伪造成功。
pub fn icon_key_exists(key: &str) -> bool {
    super::SemanticIcon::from_key(key).is_some() || svg(key).is_some()
}
impl super::IconData {
    pub(crate) fn get_or_create_builtin(
        key: &str,
        size: u32,
    ) -> Result<std::sync::Arc<super::CachedIconData>, String> {
        let source = svg(key).ok_or_else(|| format!("内嵌图标不存在：{key}"))?;
        super::cache::get_or_create(&format!("builtin:{key}:{size}"), || {
            let mut data = Self::from_svg(source, size)?;
            if key.starts_with("material:") {
                // tiny-skia输出预乘RGBA；原Image管线使用直通Alpha，边缘需还原颜色。
                for pixel in data.pixels.as_chunks_mut::<4>().0 {
                    let alpha = pixel[3] as u16;
                    if alpha > 0 && alpha < 255 {
                        for channel in &mut pixel[..3] {
                            *channel =
                                (((*channel as u16) * 255 + alpha / 2) / alpha).min(255) as u8;
                        }
                    }
                }
                data.icon_type = super::IconType::Image(key.to_owned());
            }
            Ok(data)
        })
    }
}
