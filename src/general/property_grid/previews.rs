//! 图片预览按原引用身份查找；索引仅由宿主发布，不在 UI 进行文件读取或解码。
use super::*;
use std::{collections::HashMap, sync::Arc};

impl PropertyGrid {
    /// 替换只读展示快照。更新缩略图不会修改属性或产生撤销记录。
    pub fn set_asset_previews(&mut self, previews: Arc<HashMap<String, crate::AssetPreview>>) {
        self.asset_previews = previews;
    }

    /// 查询原引用的真实像素，空引用或缺失资源保持无预览状态。
    pub fn asset_preview(&self, reference: &AssetReference) -> Option<&crate::AssetPreview> {
        reference
            .id
            .as_ref()
            .and_then(|id| self.asset_previews.get(id))
    }

    pub(crate) fn asset_preview_snapshot(&self) -> Arc<HashMap<String, crate::AssetPreview>> {
        self.asset_previews.clone()
    }

    /// 宿主只为实际可见资源字段准备预览，不扫描折叠或滚动区之外的整个文档。
    pub fn visible_asset_references(&self) -> Vec<&AssetReference> {
        self.rows()
            .into_iter()
            .filter(|row| row.rect.y < self.size.1 && row.rect.bottom() > 0.0)
            .filter_map(|row| match row.target {
                PropertyGridTarget::Item(section, item) => {
                    match &self.sections[section].items[item].value {
                        PropertyGridValue::Asset(reference) if !reference.is_empty() => {
                            Some(reference)
                        }
                        _ => None,
                    }
                }
                _ => None,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resource_property_draws_real_image_inside_original_field_bounds() {
        for read_only in [false, true] {
            let reference = AssetReference::new("Texture", "texture", "albedo.png");
            let mut grid = PropertyGrid::new(vec![PropertyGridSection::new(
                "material",
                "材质",
                vec![
                    PropertyGridItem::new(
                        "albedo",
                        "基础颜色纹理",
                        PropertyGridValue::Asset(reference),
                    )
                    .read_only(read_only),
                ],
            )])
            .size(420.0, 240.0);
            let preview = crate::AssetPreview::new(vec![12, 34, 56, 128].into(), 1, 1).unwrap();
            grid.set_asset_previews(Arc::new(HashMap::from([("texture".into(), preview)])));
            let field = grid.property_field_rect("albedo").unwrap();
            let mut ctx = UIRenderContext::new_headless(420, 240, crate::Theme::light());
            Component::render(&mut grid, &mut ctx);
            let extent = field.height - 8.0;
            assert!(
                ctx.image_renderer
                    .data
                    .vertices
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .any(|quad| {
                        (quad[0].position[0] - field.x - 5.0).abs() < 0.01
                            && (quad[0].position[1] - field.y - 4.0).abs() < 0.01
                            && (quad[1].position[0] - quad[0].position[0] - extent).abs() < 0.01
                            && (quad[2].position[1] - quad[0].position[1] - extent).abs() < 0.01
                    }),
                "纹理不能只投影到索引，必须生成字段内的图像批次"
            );
            assert!(grid.take_action().is_none());
        }
    }
}
