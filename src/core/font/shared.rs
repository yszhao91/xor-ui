//! 默认字体在线程内共享唯一Rc所有者；显式new/with_fonts保持独立数据库。
use super::{FontError, FontSystem};
use std::cell::RefCell;
use std::rc::Rc;

thread_local! {
    // UI保持在创建线程；默认控件测量与渲染复用同一整形缓存和字体注册结果。
    // 所有者直到线程退出才释放，避免每帧临时Tooltip重复扫描系统字体。
    static DEFAULT_FONT_SYSTEM: RefCell<Option<Result<Rc<FontSystem>, FontError>>> =
        const { RefCell::new(None) };
}

impl FontSystem {
    /// 默认UI字体所有者；失败保留原字体发现错误，不创建第二套近似度量状态。
    pub(crate) fn shared() -> Result<Rc<Self>, FontError> {
        DEFAULT_FONT_SYSTEM.with(|slot| {
            slot.borrow_mut()
                .get_or_insert_with(|| Self::new().map(Rc::new))
                .clone()
        })
    }

    /// 在创建任何控件/渲染上下文前安装应用字体。测量与绘制继续共享唯一缓存。
    /// 已使用的字体所有者不能替换，否则会使既有布局和GPU字形缓存失配。
    pub fn install_shared_font_data(
        fonts: impl IntoIterator<Item = Vec<u8>>,
    ) -> Result<(), FontError> {
        DEFAULT_FONT_SYSTEM.with(|slot| {
            let mut slot = slot.borrow_mut();
            if slot.is_some() {
                return Err(FontError::FontDatabase(
                    "共享字体已初始化，须在创建UI前安装字体".to_owned(),
                ));
            }
            *slot = Some(Ok(Rc::new(Self::from_font_data(fonts)?)));
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_owner_is_shared_while_explicit_new_stays_independent() {
        let first = FontSystem::shared().unwrap();
        let second = FontSystem::shared().unwrap();
        let explicit = Rc::new(FontSystem::new().unwrap());
        assert!(Rc::ptr_eq(&first, &second));
        assert!(!Rc::ptr_eq(&first, &explicit));
    }
}
