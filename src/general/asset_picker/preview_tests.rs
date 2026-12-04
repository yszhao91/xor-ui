//! 选择器保持用户筛选并接收后台到达的真实像素，不隐式写入引用。
use super::*;

#[test]
fn resource_picker_replaces_pending_preview_without_resetting_selection_or_search() {
    let item = AssetItem::new("texture", "stone.png", "Assets/Stone", AssetType::Image);
    let mut picker = AssetPicker::default();
    picker.open(
        "纹理".into(),
        AssetType::Image,
        vec![AssetPickerEntry {
            item: item.clone(),
            enabled: true,
        }],
        Some("texture"),
    );
    picker.search.set_value("stone");
    picker.folder_value = "Assets/Stone".into();
    picker.folder.set_value("Assets/Stone");
    let mut ready = item;
    let preview = crate::AssetPreview::new(vec![12, 34, 56, 255].into(), 1, 1).unwrap();
    ready.preview = Some(preview.clone());
    picker.replace_entries(vec![AssetPickerEntry {
        item: ready,
        enabled: true,
    }]);
    assert_eq!(picker.search.value(), "stone");
    assert_eq!(picker.folder_value, "Assets/Stone");
    assert_eq!(picker.selected.as_deref(), Some("texture"));
    assert_eq!(picker.selected_entry().unwrap().item.preview, Some(preview));
    assert!(picker.take_result().is_none());
    picker.replace_entries(Vec::new());
    assert!(picker.selected_entry().is_none());
    assert!(picker.folder_value.is_empty());
    assert!(picker.take_result().is_none());
}
