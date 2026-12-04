//! 原VS Code文件主题映射；完整名称优先，其次最长复合后缀，最后通用文件。
use once_cell::sync::Lazy;
use serde::Deserialize;
use std::collections::BTreeMap;
#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Associations {
    #[serde(default)]
    file_extensions: BTreeMap<String, String>,
    #[serde(default)]
    file_names: BTreeMap<String, String>,
    #[serde(default)]
    folder_names: BTreeMap<String, String>,
    #[serde(default)]
    folder_names_expanded: BTreeMap<String, String>,
}
#[derive(Deserialize)]
struct Definition {
    #[serde(rename = "iconPath")]
    path: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FileTheme {
    icon_definitions: BTreeMap<String, Definition>,
    #[serde(flatten)]
    associations: Associations,
    #[serde(default)]
    light: Associations,
    file: String,
    folder: String,
    folder_expanded: String,
}
static THEME: Lazy<FileTheme> = Lazy::new(|| {
    serde_json::from_str(include_str!("../../../icons/vendor/material-theme.json"))
        .expect("固定Material主题有效")
});
impl Associations {
    fn file(&self, name: &str) -> Option<&str> {
        self.file_names
            .get(name)
            .or_else(|| {
                name.match_indices('.')
                    .find_map(|(i, _)| self.file_extensions.get(&name[i + 1..]))
            })
            .map(String::as_str)
    }
    fn folder(&self, name: &str, expanded: bool) -> Option<&str> {
        (if expanded {
            &self.folder_names_expanded
        } else {
            &self.folder_names
        })
        .get(name)
        .map(String::as_str)
    }
}
fn asset_name(path: &str) -> &str {
    path.strip_prefix("./../icons/")
        .or_else(|| path.strip_prefix("../icons/"))
        .unwrap_or(path)
        .trim_end_matches(".svg")
}
/// 相同解析器供目录树、网格和文档标签使用；不访问文件系统。
pub fn file_icon_key(path: &str, directory: bool, expanded: bool, light: bool) -> String {
    if !directory {
        if let Some(kind) = xor_document::kind_for_path(std::path::Path::new(path)) {
            return kind.info().icon.clone();
        }
        let name = path
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or(path)
            .to_ascii_lowercase();
        let legacy = if name == "xor-project.json" {
            Some(xor_document::NativeKind::Project)
        } else if name.ends_with(".xor-scene.json") {
            Some(xor_document::NativeKind::Scene)
        } else if name.ends_with(".xormodeler") || name.ends_with(".xor-cad") {
            Some(xor_document::NativeKind::Model)
        } else {
            None
        };
        if let Some(kind) = legacy {
            return kind.info().icon.clone();
        }
    }
    let theme = &*THEME;
    let name = path
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(path)
        .to_lowercase();
    let owned = if name == "xor-project.json" {
        Some("settings")
    } else if name.ends_with(".xor-scene.json") {
        Some("3d")
    } else {
        match name.rsplit('.').next().unwrap_or("") {
            "xorproj" => Some("settings"),
            "xormodeler" | "xor-cad" => Some("architecture"),
            "xsl" => Some("shader"),
            "prefab" => Some("3d"),
            "heightfield" => Some("image"),
            "xor-scene" | "xorscene" | "gltf" | "glb" | "fbx" | "obj" | "stl" => Some("3d"),
            "step" | "stp" | "iges" | "igs" | "dwg" | "dxf" | "ifc" | "rvt" | "skp" | "sldprt"
            | "sldasm" => Some("architecture"),
            _ => None,
        }
    };
    let id = if directory {
        (if light {
            theme.light.folder(&name, expanded)
        } else {
            None
        })
        .or_else(|| theme.associations.folder(&name, expanded))
        .unwrap_or(if expanded {
            &theme.folder_expanded
        } else {
            &theme.folder
        })
    } else {
        owned
            .or_else(|| if light { theme.light.file(&name) } else { None })
            .or_else(|| theme.associations.file(&name))
            .unwrap_or(&theme.file)
    };
    let name = theme
        .icon_definitions
        .get(id)
        .map(|d| asset_name(&d.path))
        .unwrap_or(id);
    format!("material:{name}")
}
/// 所有声明（包括浅色变体、目录展开和预备语言）必须解析到真实内嵌图标。
pub fn missing_file_theme_icons() -> Vec<String> {
    THEME
        .icon_definitions
        .iter()
        .filter(|(_, d)| !super::icon_key_exists(&format!("material:{}", asset_name(&d.path))))
        .map(|(id, _)| id.clone())
        .collect()
}
