//! 外部消费者使用同一公开字体入口，不依赖仓库字体或浏览器私有实现。
use xor_ui::FontSystem;

#[test]
fn malformed_font_data_is_explicitly_rejected() {
    assert!(FontSystem::from_font_data([]).is_err());
    assert!(FontSystem::from_font_data([b"not a font".to_vec()]).is_err());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn application_font_bytes_share_the_original_shaping_owner() {
    // 与既有字体测试相同的原生前置：平台装有字体；不在库中偷带商业字体。
    let fonts = FontSystem::new().expect("系统字体");
    let path = fonts.font_paths().into_iter().next().expect("系统字体文件");
    let bytes = std::fs::read(path).expect("可读字体");
    let explicit = FontSystem::from_font_data([bytes.clone()]).expect("字节字体");
    assert!(!explicit.shape_text("Xor", 16.0).glyphs.is_empty());
    // 新线程给共享Owner一个未初始化的生命周期，避免修改其它测试的全局字体。
    std::thread::spawn(move || {
        assert!(FontSystem::install_shared_font_data([b"invalid".to_vec()]).is_err());
        FontSystem::install_shared_font_data([bytes.clone()]).expect("先安装后建UI");
        assert!(FontSystem::install_shared_font_data([bytes]).is_err());
        let _input = xor_ui::Input::new(xor_ui::InputConfig::default());
    })
    .join()
    .unwrap();
}
