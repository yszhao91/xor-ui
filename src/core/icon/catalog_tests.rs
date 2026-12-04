//! 全量真实SVG验证与文件类型映射，缺失图标不能由通用问号掩盖。
use super::*;
#[test]
fn every_prepared_icon_parses_and_every_file_theme_definition_exists() {
    assert_eq!(builtin_icon_names("codicon").len(), 639);
    assert_eq!(builtin_icon_names("material").len(), 1251);
    assert!(
        missing_file_theme_icons().is_empty(),
        "{:?}",
        missing_file_theme_icons()
    );
    for set in ["codicon", "material"] {
        for name in builtin_icon_names(set) {
            let key = format!("{set}:{name}");
            let svg = catalog::svg(&key).expect("已注册资源");
            IconData::from_svg(svg, 16).unwrap_or_else(|error| panic!("{key}: {error}"));
        }
    }
}
#[test]
fn names_compound_extensions_light_variants_and_domain_files_resolve_consistently() {
    for path in [
        "main.RS",
        "README.md",
        "package.json",
        "script.ps1",
        "settings.toml",
        "model.step",
        "building.ifc",
        "file.sldasm",
        "design.skp",
        "material.xormat",
        "scene.xs",
        "workspace.xp",
        "strange.custom",
    ] {
        for light in [false, true] {
            let key = file_icon_key(path, false, false, light);
            assert!(icon_key_exists(&key), "{path}: {key}");
            assert_eq!(
                key,
                file_icon_key(&format!("folder\\{path}"), false, false, light)
            );
        }
    }
    assert_eq!(
        file_icon_key("main.RS", false, false, false),
        file_icon_key("main.rs", false, false, false)
    );
    assert_ne!(
        file_icon_key("types.d.ts", false, false, false),
        file_icon_key("types.ts", false, false, false)
    );
    assert_ne!(
        file_icon_key("src", true, false, false),
        file_icon_key("src", true, true, false)
    );
    assert_ne!(
        file_icon_key("scene.xs", false, false, false),
        file_icon_key("settings.json", false, false, false)
    );
    assert!(!icon_key_exists("material:missing-test-icon"));
}

#[test]
fn actual_native_file_names_have_prepared_icons_in_tree_grid_and_document_tabs() {
    for (path, expected) in [
        ("project.xp", "native-project"),
        ("Main.xs", "scene"),
        ("Part.xm", "mesh"),
        ("Legacy.xor-cad", "mesh"),
        // 旧 .mat 读取时沿正式 .xmt 材质识别，程序源保留着色器图标。
        ("Surface.xmt", "material"),
        ("Surface.mat", "material"),
        ("Surface.xsl", "material:shader"),
        ("Assembly.prefab", "material:3d"),
        ("Terrain.heightfield", "material:image"),
    ] {
        assert!(icon_key_exists(expected));
        for light in [false, true] {
            assert_eq!(file_icon_key(path, false, false, light), expected);
        }
    }
}
#[test]
fn native_short_names_and_full_aliases_share_the_registered_icon() {
    // 独立包复用文档Owner的完整登记表；全仓脚本继续核对它与作者规范一致。
    for entry in xor_document::catalog() {
        for suffix in std::iter::once(&entry.suffix).chain(&entry.aliases) {
            assert_eq!(
                super::file_icon_key(&format!("文件{suffix}"), false, false, false),
                entry.icon,
                "{suffix}"
            );
        }
    }
}
