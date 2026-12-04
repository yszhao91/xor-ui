# 第三方资源说明

`xor-ui` 自有源码沿 [MIT](LICENSE) 许可。以下是随源码包携带的图标与字体来源，
不是将第三方资源重新许可为 MIT，也不是全部 Cargo 依赖的法律审查结果。

| 资源 | 固定来源 | 随附许可与记录 |
| --- | --- | --- |
| VS Code Codicons | 0.0.46-24，补充箭头 0.0.46-40 | [资源 CC BY 4.0](icons/vendor/codicons-LICENSE.txt)、[代码 MIT](icons/vendor/codicons-LICENSE-CODE.txt)、[来源/哈希](icons/vendor/sources.json)、[补充来源](icons/vendor/chat-submit-source.json) |
| Material Icon Theme | 5.39.0 | [MIT](icons/vendor/material-LICENSE.txt)、[来源/哈希](icons/vendor/sources.json) |
| Lucide 本地 SVG | 文件保留 `lucide-static v1.14.0` 原注释 | [上游 ISC 与派生 Feather MIT 全文](icons/vendor/lucide-LICENSE.txt)、[取得地址/日期/SHA-256](icons/vendor/lucide-license-source.json) |
| Xor UI Demo Sans 演示字体 | 官方 Noto Sans CJK SC 2.004，提交 `523d033d6cb47f4a80c58a35753646f5c3608a78`；仅子集化并更改派生名称 | [SIL OFL 1.1 全文](examples/minimal/assets/OFL.txt)、[原版权](examples/minimal/assets/FONT-COPYRIGHT.txt)、[来源与修改](examples/minimal/assets/FONT-PROVENANCE.md)、[版本/哈希/字形范围](examples/minimal/assets/font-provenance.json) |

自有领域图标仍由原语义目录管理。厂商品牌图形不用于 Xor 产品标识。
新增或替换图标必须同时记录来源、版本和许可，不得删除原署名。
Rust 依赖按实际 Cargo.lock 的包元数据和许可记录核验；本清单不替代发行时的依赖审计。
最小 Web 示例携带的派生字体仍按 OFL 1.1 分发，不改为 MIT；应同时保留字体、OFL、原版权及来源记录。它是 3.28 MiB 的有限字形子集，不代表完整 CJK 字库。用户也可本地提供有授权的字体；本包不携带操作系统商业字体或用户自选字体。
