//! 项目面板和选择弹窗共用目录选项投影；目录由宿主提供，不读取磁盘。
use crate::SelectOption;
pub(crate) fn directory_options(paths: impl IntoIterator<Item = String>) -> Vec<SelectOption> {
    let mut paths = paths.into_iter().collect::<Vec<_>>();
    paths.retain(|p| !p.trim().is_empty());
    paths.sort();
    paths.dedup();
    std::iter::once(SelectOption::new("", crate::t("asset.picker.all_folders")))
        .chain(
            paths
                .into_iter()
                .map(|path| SelectOption::new(path.clone(), path)),
        )
        .collect()
}
