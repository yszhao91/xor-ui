//! 私有声明宏只生成语义合同；不修改厂商资源，不持有第二个图标目录。
macro_rules! semantic_local_svg {
    ($file:literal, local) => {
        Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/icons/svg/",
            $file
        )))
    };
    ($file:literal) => {
        None
    };
}
macro_rules! semantic_icons {
    ($($variant:ident => ($key:literal, $file:literal $(, $source:ident)?)),+ $(,)?) => {
        /// UI操作语义；追加来源标记不改变Serde身份、顺序或缓存键。
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
        pub enum SemanticIcon { $($variant),+ }
        impl SemanticIcon {
            /// 对应稳定SVG文件名。
            pub fn file_name(self) -> &'static str { match self { $(Self::$variant => $file),+ } }
            /// 稳定缓存键，与显示语言无关。
            pub fn key(self) -> &'static str { match self { $(Self::$variant => $key),+ } }
            /// 未知插件键返回None，不伪造回退语义。
            pub fn from_key(key: &str) -> Option<Self> { match key { $($key => Some(Self::$variant)),+, _ => None } }
            /// 必需语义与原声明顺序一一对应。
            pub fn all_required() -> &'static [Self] { &[$(Self::$variant),+] }
            /// 只有显式local记录编译期内嵌自有源；不能在data另维护名单。
            pub(super) fn local_svg(self) -> Option<&'static str> {
                match self { $(Self::$variant => semantic_local_svg!($file $(, $source)?)),+ }
            }
            /// 按文件的冷诊断/兼容入口仍借同一目录，不另设资源白名单。
            pub(super) fn local_svg_by_file(file_name: &str) -> Option<&'static str> {
                Self::all_required().iter().find_map(|icon| {
                    if icon.file_name() == file_name { icon.local_svg() } else { None }
                })
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use super::super::SemanticIcon;
    use crate::core::icon::{IconData, IconType, missing_semantic_icons};
    #[test]
    fn local_sources_are_embedded_once_and_do_not_fake_unknown_resources() {
        let mut files = std::collections::HashSet::new();
        for &icon in SemanticIcon::all_required() {
            let Some(source) = icon.local_svg() else {
                continue;
            };
            assert!(files.insert(icon.file_name()), "自有资源只能声明一次");
            assert_eq!(
                SemanticIcon::local_svg_by_file(icon.file_name()),
                Some(source)
            );
            assert_eq!(IconData::embedded_svg(icon.file_name()), Some(source));
            let expected = IconData::from_svg(source, 24).expect("实际local源可栅格化");
            let actual = IconData::from_semantic(icon, 24).expect("实际语义入口可栅格化");
            assert!(matches!(actual.icon_type, IconType::Semantic(value) if value==icon));
            assert_eq!(actual.pixels, expected.pixels, "厂商同名键不能替换自有源");
        }
        assert_eq!(files.len(), 25, "原9及本节点16自有资源必须全部进入目录");
        assert!(
            missing_semantic_icons().is_empty(),
            "{:?}",
            missing_semantic_icons()
        );
        assert_eq!(
            SemanticIcon::local_svg_by_file("xor-missing-local-test.svg"),
            None
        );
        assert!(IconData::embedded_svg("xor-missing-local-test.svg").is_none());
    }
}
