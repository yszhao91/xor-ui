//! 演示目录投影原组件注册表；注册/公共API与实际示例覆盖是不同事实。
use serde_json::{Value, json};
use xor_ui::{ComponentCategory as G, ComponentRegistry};

pub fn catalog() -> Value {
    let registry = ComponentRegistry::with_builtins();
    let mut ordered: Vec<_> = registry.iter().collect();
    ordered.sort_by_key(|item| (item.category, item.type_name.clone()));
    let entries: Vec<_> = ordered.into_iter().map(|item| {
        let domain = match item.category {
            G::Foundation => ("foundation", "基础与主题"),
            G::Layout => ("layout", "布局与滚动"),
            G::Action => ("action", "动作与工具栏"),
            G::Navigation => ("navigation", "导航与命令"),
            G::DataEntry => ("data-entry", "输入与编辑"),
            G::DataDisplay => ("data-display", "数据与资源"),
            G::Feedback => ("feedback", "反馈与弹层"),
            G::Visualization => ("visualization", "绘图与视口"),
            G::Workbench => ("workbench", "专业工作台"),
        };
        json!({"id":item.id, "type":item.type_name,
            "api":format!("xor_ui::{}",item.type_name),
            "domain":domain.0,"domain_label":domain.1,
            "role":format!("{:?}",item.role),"api_stability":format!("{:?}",item.stability),
            "declared_interactions":item.capabilities.iter().map(|value|format!("{value:?}")).collect::<Vec<_>>(),
            "stories":stories(&item.id)})
    }).collect();
    let widgets = entries
        .iter()
        .filter(|entry| entry["role"] != "Infrastructure")
        .count();
    let with_story = entries
        .iter()
        .filter(|entry| {
            entry["stories"]
                .as_array()
                .is_some_and(|value| !value.is_empty())
        })
        .count();
    json!({"schema":"xor-ui-public-capabilities/1", "registry_entries":entries.len(),
        "widget_entries":widgets, "with_example_entries":with_story, "entries":entries,
        "stories":story_info(),
        "coverage_semantics":"stories只表示真实示例接线，不表示所有交互、Web IME、无障碍或性能已验收"})
}

fn story_info() -> Value {
    json!({
        "basic":{"title":"最小接入", "description":"按钮回调、文字输入与一个原生运行时。", "source":include_str!("app.rs")},
        "controls":{"title":"输入与选择", "description":"直接操作按钮、文字、复选框、单选组、开关、滑条和下拉菜单。", "source":include_str!("gallery/controls.rs")},
        "data":{"title":"树、列表与表格", "description":"展开、选择、滚动和排序使用组件自身的数据模型。", "source":include_str!("gallery/data.rs")},
        "layout":{"title":"标签页与布局", "description":"切换标签、调整布局，观察真实的换行和滚动。", "source":include_str!("gallery/layout.rs")},
        "feedback":{"title":"反馈与菜单", "description":"菜单、提示、警告与可确认/取消的模态框。", "source":include_str!("gallery/feedback.rs")},
        "workbench":{"title":"专业工作台组合", "description":"同一原生工作台中的Dock、层级、资源与Inspector。视口是2D示意；宿主意图仅记录。", "source":include_str!("gallery/workbench.rs")}
    })
}

fn stories(id: &str) -> &'static [&'static str] {
    match id {
        "xor-ui.button" | "xor-ui.input" => &["basic", "controls"],
        "xor-ui.checkbox" | "xor-ui.radio" | "xor-ui.switch" | "xor-ui.slider"
        | "xor-ui.select" => &["controls"],
        "xor-ui.list" | "xor-ui.tree" | "xor-ui.table" => &["data"],
        "xor-ui.tabs" | "xor-ui.flexbox" | "xor-ui.scroll-view" => &["layout"],
        "xor-ui.menu" | "xor-ui.modal" | "xor-ui.alert" | "xor-ui.tooltip" => &["feedback"],
        "xor-ui.container" | "xor-ui.text" => &["controls", "data", "layout", "feedback"],
        "xor-ui.editor-workbench" | "xor-ui.editor-inspector" | "xor-ui.dock" | "xor-ui.canvas" => {
            &["workbench"]
        }
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalog_only_links_real_story_routes_and_keeps_uncovered_capabilities_visible() {
        let catalog = catalog();
        let entries = catalog["entries"].as_array().unwrap();
        assert!(
            entries
                .iter()
                .any(|entry| entry["id"] == "xor-ui.color-picker"
                    && entry["stories"].as_array().unwrap().is_empty())
        );
        for entry in entries {
            for route in entry["stories"].as_array().unwrap() {
                let key = route.as_str().unwrap();
                assert!(
                    key == "basic" || super::super::gallery::Category::parse(key).is_ok(),
                    "无真实装配的目录路由:{key}"
                );
            }
        }
        assert_eq!(
            catalog["registry_entries"].as_u64().unwrap() as usize,
            ComponentRegistry::with_builtins().iter().count()
        );
    }
}
