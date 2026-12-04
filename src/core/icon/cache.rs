//! 原图标缓存保存不可变共享像素和一次内容身份；不持GPU或第二张目录。
use super::{IconData, IconType};
use crate::core::renderer::{ImageHandle, ImageRenderContext};
use once_cell::sync::Lazy;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

pub(crate) struct CachedIconData {
    data: IconData,
    image_identity: Option<ImageHandle>,
}
impl CachedIconData {
    // 不借出可变像素，保证一次内容身份在共享资源整个寿命内有效。
    pub(crate) fn data(&self) -> &IconData {
        &self.data
    }
    pub(crate) fn image_identity(&self) -> Option<ImageHandle> {
        self.image_identity
    }
}
static ICON_CACHE: Lazy<Mutex<HashMap<String, Arc<CachedIconData>>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

pub(crate) fn get_or_create(
    key: &str,
    creator: impl FnOnce() -> Result<IconData, String>,
) -> Result<Arc<CachedIconData>, String> {
    let mut cache = ICON_CACHE.lock().unwrap();
    if let Some(icon) = cache.get(key) {
        return Ok(Arc::clone(icon));
    }
    let data = creator()?;
    let mask = matches!(data.icon_type, IconType::Svg(_) | IconType::Semantic(_));
    let image_identity =
        ImageRenderContext::content_identity(&data.pixels, data.width, data.height, mask);
    let icon = Arc::new(CachedIconData {
        data,
        image_identity,
    });
    cache.insert(key.to_owned(), Arc::clone(&icon));
    Ok(icon)
}

pub(super) fn clear() {
    ICON_CACHE.lock().unwrap().clear();
}

#[cfg(test)]
mod tests;
