//! 只处理目录行的显示名称；不访问磁盘，不解释领域文件内容。

pub(super) fn new_name(action: &str, name: &str) -> String {
    let suffix = if action == "project/new_markdown" {
        Some("md")
    } else {
        action
            .strip_prefix("project/new_text/")
            .or_else(|| action.strip_prefix("project/new_native/"))
            .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric()))
    };
    match suffix {
        Some(suffix) if !name.trim().is_empty() && !name.contains('.') => {
            format!("{name}.{suffix}")
        }
        _ => name.to_owned(),
    }
}

pub(super) fn copy_name(name: &str, directory: bool, index: usize) -> String {
    // 原生场景等使用复合后缀；副本编号放在完整后缀之前，继续由原Reader识别。
    let split = (!directory && !name.starts_with('.'))
        .then(|| name.find('.'))
        .flatten()
        .unwrap_or(name.len());
    format!("{} copy{index}{}", &name[..split], &name[split..])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn explicit_extensions_dotfiles_and_empty_names_are_preserved() {
        for (action, typed, expected) in [
            ("project/new_markdown", "说明", "说明.md"),
            ("project/new_text/rs", "main", "main.rs"),
            ("project/new_text/rs", "main.py", "main.py"),
            ("project/new_text/json", ".gitignore", ".gitignore"),
            ("project/new_markdown", "", ""),
            ("project/new_markdown", "  ", "  "),
            ("project/new_text/../bad", "main", "main"),
            ("project/new_folder", "Assets", "Assets"),
        ] {
            assert_eq!(new_name(action, typed), expected);
        }
    }
    #[test]
    fn copies_preserve_native_compound_suffix_and_directory_identity() {
        assert_eq!(copy_name("Building.xs", false, 1), "Building copy1.xs");
        assert_eq!(copy_name("GearPair.xm", false, 2), "GearPair copy2.xm");
        assert_eq!(copy_name("docs.v1", true, 1), "docs.v1 copy1");
        assert_eq!(copy_name(".gitignore", false, 1), ".gitignore copy1");
    }
}
