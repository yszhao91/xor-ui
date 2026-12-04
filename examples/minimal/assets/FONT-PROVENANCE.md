# 演示字体来源与分发

`xor-ui-demo-sans.otf` 是 **Xor UI Demo Sans Regular**，从官方 Noto Sans CJK SC Regular 2.004 制作的演示子集，不是完整 CJK 字库。它只用于提供可直接运行的示例；自选字体入口仍保留。

## 原始来源

- 官方项目：[notofonts/noto-cjk](https://github.com/notofonts/noto-cjk)。
- 官方发行：[Sans2.004](https://github.com/notofonts/noto-cjk/releases/tag/Sans2.004)。
- 固定提交：`523d033d6cb47f4a80c58a35753646f5c3608a78`。
- [源字体](https://raw.githubusercontent.com/notofonts/noto-cjk/523d033d6cb47f4a80c58a35753646f5c3608a78/Sans/OTF/SimplifiedChinese/NotoSansCJKsc-Regular.otf)，16,437,364 字节。
- 源版本元数据：`Version 2.004;hotconv 1.0.118;makeotfexe 2.5.65603`。
- 源 SHA256：`2c76254f6fc379fddfce0a7e84fb5385bb135d3e399294f6eeb6680d0365b74b`。
- 来源与许可核验日期：2026-12-02；未使用 Windows 系统字体字节。

## 许可与修改

原版权为 `© 2014-2021 Adobe (http://www.adobe.com/).`，另见 [版权文件](FONT-COPYRIGHT.txt)。
原字体及本派生字体均按 **SIL Open Font License 1.1** 分发；[OFL.txt](OFL.txt) 保留[固定提交的原文](https://raw.githubusercontent.com/notofonts/noto-cjk/523d033d6cb47f4a80c58a35753646f5c3608a78/LICENSE)，不改为项目默认 MIT 许可。分发时应同时保留字体、原版权、OFL 与此来源说明，不把字体单独出售。

本例只做 Unicode 子集化与派生名称更改，字形轮廓来自原字体。家族、完整字体名和 PostScript 名已改为 `Xor UI Demo Sans` / `XorUIDemoSans-Regular`；原版权、版本与许可元数据保留。此名称不表示上游作者认可或为本演示背书。

## 大小与字形范围

- 输出：3,434,120 字节，约 **3.28 MiB**，低于 5 MiB 预算。
- 输出 SHA256：`64f76b14123e7e2e1a7371ee90f1db7f6657a7d221d485e48df47315bab10bed`。
- 实际 Unicode 映射：**7,619** 个，逐项列在 [font-codepoints.txt](font-codepoints.txt)。
- 请求范围为 ASCII 可打印字符、Latin-1、Python 标准 GB2312 编码表及当前 Rust 演示字面量；保留字体工具需要的整形闭包和缺字轮廓。不是全部汉字、全部繁体字或完整多语言支持。
- 请求集合在源字体与生成字体中均逐项核对，没有静默删除请求字符。工具补充的 bidi 镜像 `U+223C`、`U+29A3` 原字体没有提供，未凭空补字；它们不是本例请求范围。
- 此字形检查不等于 Rust 字体整形/GPU 出图已验收，更不等于 Web 中文 IME 已接通。

机器可读记录见 [font-provenance.json](font-provenance.json)，包含上游、OFL、输出 hash 与工具版本。

## 重建

在本 `minimal` 目录执行；源码与许可直接从上述固定官方提交下载，不克隆整个字体仓库：

```powershell
uv run --no-project --no-cache --with fonttools==4.60.1 python font_subset.py
```

[font_subset.py](../font_subset.py) 使用 [fontTools 4.60.1](https://github.com/fonttools/fonttools/tree/4.60.1) 的原子集算法，不自行实现字形压缩。源字体/许可必须匹配已有记录的 SHA256；全部请求字形和输出大小在写入后再次核验。开发者变更演示文字后应重建并重新核对 hash/覆盖记录，再进行实际浏览器验收。
