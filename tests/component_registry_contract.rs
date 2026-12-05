//! 目录名称必须指向默认公开API中的真实控件，不能把纯数据当成可绘制组件。
use std::collections::BTreeSet;
use xor_ui::{Component, ComponentRegistry};

fn widget<T: Component>(registry: &ComponentRegistry, id: &str, public_name: &str) {
    let descriptor = registry.get(id).expect("公开控件须能发现");
    assert_eq!(
        descriptor.type_name,
        public_name,
        "公开类型{}的目录错误",
        std::any::type_name::<T>()
    );
}

#[test]
fn exported_widgets_are_discoverable_and_data_aliases_are_not_views() {
    let registry = ComponentRegistry::with_builtins();
    widget::<xor_ui::AssetItemView>(&registry, "xor-ui.asset-item", "AssetItemView");
    widget::<xor_ui::LayoutContainer>(&registry, "xor-ui.container", "LayoutContainer");
    widget::<xor_ui::Alert>(&registry, "xor-ui.alert", "Alert");
    widget::<xor_ui::ColorPicker>(&registry, "xor-ui.color-picker", "ColorPicker");
    widget::<xor_ui::TypographyText>(&registry, "xor-ui.text", "TypographyText");
    widget::<xor_ui::EditorWorkbench>(&registry, "xor-ui.editor-workbench", "EditorWorkbench");
    widget::<xor_ui::EditorInspector>(&registry, "xor-ui.editor-inspector", "EditorInspector");
}

#[test]
fn builtin_assembly_preserves_unique_ids_and_all_declared_domains() {
    let descriptors = xor_ui::builtin_component_descriptors();
    let mut ids = BTreeSet::new();
    let mut domains = BTreeSet::new();
    for descriptor in &descriptors {
        assert!(
            ids.insert(&descriptor.id),
            "重复目录ID不能被BTreeMap悄悄覆盖"
        );
        domains.insert(descriptor.category);
    }
    assert_eq!(domains.len(), 9);
    assert_eq!(
        ComponentRegistry::with_builtins().iter().count(),
        descriptors.len()
    );
}
