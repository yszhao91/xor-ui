# 内嵌图标资源

操作图标使用 Microsoft VS Code Codicons，文件/目录图标使用 Material Icon Theme。固定版本、原仓库、下载地址、SHA-512 与数量见 sources.json；许可原文随资源保存。

本地SVG中保留Lucide v1.14.0来源注释的资源，其上游完整许可见lucide-LICENSE.txt，取得地址/哈希见lucide-license-source.json；总入口见../../THIRD_PARTY_NOTICES.md。

Codicons 的 SVG 内容按上游 CC BY 4.0 保留署名，其代码按 MIT；Material Icon Theme 按随附 MIT 许可。资源整体原样打包为 JSON，未改变图形内容。上游品牌图形不用于 Xor 产品标识。

更新入口：tools/icons/sync_builtin_icons.py。导入只下载并校验资源，不运行 npm 脚本。新专业领域继续用同一目录贡献语义图标，不创建第二个图标缓存或渲染器。

Chat Submit 单个补充资源使用固定 VS Code 提交对应的 Codicons 0.0.46-40 原始 arrow-up-compact.svg，未修改形状；来源、SHA-512/SHA-256 与许可见 chat-submit-source.json。现有整套0.0.46-24目录不变。
