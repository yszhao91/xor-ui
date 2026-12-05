//! 组件能力单一目录的轻装配；分区不创建控件，也不复制组件状态。
use super::*;
macro_rules! component {
    ($id:literal, $name:literal, $category:expr, $role:expr, [$($capability:expr),*]) => {
        ComponentDescriptor::new(concat!("xor-ui.", $id), $name, $category, $role,
            ComponentStability::Stable, [$($capability),*])
    };
}
mod action;
mod data_display;
mod data_entry;
mod feedback;
mod foundation;
mod layout;
mod navigation;
mod visualization;
mod workbench;
/// 返回当前公共组件与基础设施目录；能力声明不代表生产成熟度或浏览器已验。
pub fn builtin_component_descriptors() -> Vec<ComponentDescriptor> {
    [
        foundation::descriptors(),
        layout::descriptors(),
        action::descriptors(),
        navigation::descriptors(),
        data_entry::descriptors(),
        data_display::descriptors(),
        feedback::descriptors(),
        visualization::descriptors(),
        workbench::descriptors(),
    ]
    .into_iter()
    .flatten()
    .collect()
}
