//! 示例回调与只读观测：读原控件模型，绝不把鼠标坐标或DOM值当成组件成功。
use super::widgets::Actions;
use serde_json::{Value, json};
use xor_ui::{
    Alert, Button, Checkbox, Component, EditorWorkbench, Input, List, Menu, RadioGroup, Select,
    Slider, Switch, Table, Tabs, Tooltip, Tree, TypographyText,
};

fn walk(component: &mut dyn Component, visitor: &mut dyn FnMut(&mut dyn Component)) {
    visitor(component);
    component.visit_children_mut(&mut |child| walk(child, visitor));
}

pub(super) fn resize_story(
    root: &mut dyn Component,
    width: f32,
    height: f32,
    category: super::Category,
) {
    if matches!(category, super::Category::Workbench) {
        root.visit_children_mut(&mut |child| {
            if let Some(workbench) = child.as_any_mut().downcast_mut::<EditorWorkbench>() {
                workbench.set_size((width - 32.0).max(320.0), (height - 184.0).max(400.0));
            }
        });
        return;
    }
    walk(root, &mut |component| {
        let available = (width - 32.0).max(0.0);
        if let Some(text) = component.as_any_mut().downcast_mut::<TypographyText>() {
            text.size.0 = available;
        }
        if matches!(category, super::Category::Data) {
            let column = ((available - 16.0) * 0.5).max(150.0);
            if let Some(tree) = component.as_any_mut().downcast_mut::<Tree>() {
                tree.size.0 = column;
            }
            if let Some(list) = component.as_any_mut().downcast_mut::<List>() {
                list.width = column;
            }
            if let Some(table) = component.as_any_mut().downcast_mut::<Table>() {
                table.width = available;
                for (column, fraction) in table.config.columns.iter_mut().zip([0.5, 0.28, 0.22]) {
                    column.width = Some(available * fraction);
                }
            }
        }
        if let Some(menu) = component.as_any_mut().downcast_mut::<Menu>() {
            menu.size.0 = available;
        }
        if let Some(tabs) = component.as_any_mut().downcast_mut::<Tabs>() {
            tabs.size.0 = available;
        }
        if let Some(alert) = component.as_any_mut().downcast_mut::<Alert>() {
            alert.size.0 = available;
        }
    });
}

pub(super) fn apply_actions(root: &mut dyn Component, actions: &mut Actions) {
    let mut active_tab = None;
    walk(root, &mut |component| {
        if let Some(workbench) = component.as_any_mut().downcast_mut::<EditorWorkbench>() {
            for command in workbench.take_host_commands() {
                actions.last = format!("宿主意图（未执行）：{}", command.key);
            }
        }
        if let Some(menu) = component.as_any_mut().downcast_mut::<Menu>()
            && let Some(key) = menu.take_clicked_key()
        {
            actions.last = format!("Menu: {key}");
        }
        if let Some(tabs) = component.as_any_mut().downcast_mut::<Tabs>() {
            active_tab = tabs.get_active_tab().map(|tab| tab.label.clone());
        }
    });
    if let Some(label) = active_tab {
        walk(root, &mut |component| {
            if let Some(text) = component.as_any_mut().downcast_mut::<TypographyText>()
                && text.text.starts_with("当前面板：")
            {
                text.text = format!("当前面板：{label}");
            }
        });
    }
}

pub(super) fn values(root: &mut dyn Component) -> Vec<Value> {
    let mut result = Vec::new();
    walk(root, &mut |component| {
        let value = if let Some(v) = component.as_any_mut().downcast_mut::<EditorWorkbench>() {
            Some(
                json!({"workbench_selected":v.selected_entity_ids(), "workbench_asset":v.selected_asset_id()}),
            )
        } else if let Some(v) = component.as_any_mut().downcast_mut::<Input>() {
            Some(json!({"input":v.value()}))
        } else if let Some(v) = component.as_any_mut().downcast_mut::<Checkbox>() {
            Some(json!({"checkbox":v.is_checked(),"disabled":v.is_disabled()}))
        } else if let Some(v) = component.as_any_mut().downcast_mut::<RadioGroup>() {
            Some(json!({"radio":v.get_value()}))
        } else if let Some(v) = component.as_any_mut().downcast_mut::<Switch>() {
            Some(json!({"switch":v.config.checked,"switch_progress":v.animation_progress}))
        } else if let Some(v) = component.as_any_mut().downcast_mut::<Slider>() {
            Some(json!({"slider":v.get_value()}))
        } else if let Some(v) = component.as_any_mut().downcast_mut::<Select>() {
            Some(json!({"select":v.selected_indices,"open":v.is_open}))
        } else if let Some(v) = component.as_any_mut().downcast_mut::<Tree>() {
            Some(json!({"tree":v.get_selected_keys(),"expanded":v.get_expanded_keys()}))
        } else if let Some(v) = component.as_any_mut().downcast_mut::<List>() {
            Some(json!({"list":v.selected_key()}))
        } else if let Some(v) = component.as_any_mut().downcast_mut::<Table>() {
            Some(
                json!({"table":v.selected_keys(),"sort":format!("{:?}",v.sorter),"page":v.pagination.as_ref().map(|p|p.current)}),
            )
        } else if let Some(v) = component.as_any_mut().downcast_mut::<Tabs>() {
            Some(json!({"tabs":v.config.active_key}))
        } else {
            component
                .as_any_mut()
                .downcast_mut::<Alert>()
                .map(|v| json!({"alert_closed":v.is_closed()}))
        };
        if let Some(value) = value {
            result.push(value);
        }
    });
    result
}

pub(super) fn measurements(root: &mut dyn Component) -> Vec<Value> {
    let mut result = Vec::new();
    walk(root, &mut |component| {
        let any = component.as_any_mut();
        let kind = if any.is::<EditorWorkbench>() {
            "workbench"
        } else if any.is::<Button>() {
            "button"
        } else if any.is::<Input>() {
            "input"
        } else if any.is::<Checkbox>() {
            "checkbox"
        } else if any.is::<RadioGroup>() {
            "radio"
        } else if any.is::<Switch>() {
            "switch"
        } else if any.is::<Slider>() {
            "slider"
        } else if any.is::<Select>() {
            "select"
        } else if any.is::<Tree>() {
            "tree"
        } else if any.is::<List>() {
            "list"
        } else if any.is::<Table>() {
            "table"
        } else if any.is::<Tabs>() {
            "tabs"
        } else if any.is::<Tooltip>() {
            "tooltip"
        } else if any.is::<Menu>() {
            "menu"
        } else if any.is::<Alert>() {
            "alert"
        } else {
            return;
        };
        let rect = component
            .transform()
            .local_rect_to_world(component.local_bounds());
        result.push(json!({"kind":kind,"rect":[rect.x,rect.y,rect.width,rect.height]}));
    });
    result
}
