//! 图标公共入口：语义定义、资源数据与完整性诊断。

pub mod antd_icons;
mod cache;
mod catalog;
mod data;
mod file_theme;
mod product;
mod semantic;
pub use catalog::{builtin_icon_names, icon_key_exists};
pub use file_theme::{file_icon_key, missing_file_theme_icons};

pub(crate) use cache::{CachedIconData, get_or_create as shared_icon};
pub use data::{IconData, IconType};
pub use semantic::SemanticIcon;

/// 返回所有必需的图标语义及其内嵌资源名。
pub fn semantic_icon_manifest() -> Vec<(SemanticIcon, &'static str)> {
    SemanticIcon::all_required()
        .iter()
        .map(|icon| (*icon, icon.file_name()))
        .collect()
}

/// 检查内嵌资源是否齐全；生产验收不得把回退图标当作成功。
pub fn missing_semantic_icons() -> Vec<(SemanticIcon, &'static str)> {
    semantic_icon_manifest()
        .into_iter()
        .filter(|(_, name)| IconData::embedded_svg(name).is_none())
        .collect()
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod catalog_tests;
