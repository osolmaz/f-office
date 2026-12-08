---
slug: ""
title: "快速入门"
description: "在一分钟内安装 F-Office，并完成首个 Microsoft Word (.docx) 文档的转换、检查或编辑。"
section: "快速入门"
order: 1
---

F-Office 可以打开、编辑并将 Microsoft Word (`.docx`) 文档渲染为 PDF、页面图像和浏览器画布，并保持与 Microsoft Word 一致的分页和换行效果。它基于 MIT 许可证免费开源，无需 Microsoft 许可证，也无需安装 Windows。

## 安装 CLI

选择你的平台或包管理器：

### macOS 与 Linux

```sh
curl -LsSf https://f-office.org/install.sh | sh
```

### Windows (PowerShell)

```powershell
iex (irm https://f-office.org/install.ps1)
```

### Rust (`cargo-binstall` 或 `cargo`)

```sh
cargo binstall f-office-cli
# 或从源码构建：
cargo install f-office-cli
```

## 快速体验 60 秒

创建一个空白文档，读取其块地址，将其转换为 PDF 和 PNG，并校验结构：

```sh
# 1. 创建空白 .docx 文件
foffice new report.docx --page letter

# 2. 列出段落和表格及其地址 (p1, t1/r1/c1/p1, ...)
foffice read report.docx

# 3. 渲染为 PDF 或页面 PNG
foffice convert report.docx --to pdf --outdir out
foffice convert report.docx --to png --pages 1 --dpi 144 --outdir out

# 4. 校验 OOXML 结构与引用关系
foffice check report.docx
```

## 选择集成方式

| 使用方式 | 包 / 命令 | 适用场景 |
| --- | --- | --- |
| **CLI** | `foffice` | 将 `.docx` 转换为 PDF/PNG、脚本化编辑、视觉差异对比、CI 校验 |
| **编程代理 (MCP)** | `foffice mcp --allow .` | 为 Claude Code、Cursor 或 Codex 提供结构化的 Word 读取、编辑与渲染工具 |
| **Rust 库** | `cargo add f-office` | 直接在 Rust 服务中嵌入排版、PDF 导出和 DOCX 编辑能力 |
| **浏览器与 React** | `@f-office/docs-react`、`@f-office/core` | 使用 WebAssembly 在浏览器本地渲染 `.docx` 文件 |
| **功能矩阵** | [功能支持清单](https://f-office.org/dev/features) | 查看各项 Word 功能、图表、公式与文字脚本的精确支持情况 |

## 与 Microsoft Word 对比验证

想检查 F-Office 对特定 `.docx` 文件的渲染结果与 Windows 版 Microsoft Word 相比如何？将文件拖入 [Fidelity Check](https://f-office.org/check) 进行逐页、逐像素的并排对比，或在浏览器中使用 [F-Office Docs](https://f-office.org/docs) 进行本地渲染体验。
