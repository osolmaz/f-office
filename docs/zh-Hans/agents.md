---
slug: "agents"
title: "编程代理、编辑与 MCP"
description: "通过 MCP 或 CLI 为 AI 编程代理提供确定性的 Word 读取、精准编辑与视觉验证能力。"
section: "指南"
order: 3
---

F-Office 专为需要在未安装 Microsoft Word 的环境中读取、编辑并视觉验证 Word 文档的编程代理而设计。

## 通过 MCP 连接

`foffice mcp` 通过 `stdin`/`stdout` 将 F-Office 的命令暴露为 Model Context Protocol (MCP) 工具。请务必传入 `--allow <DIR>`，将所有文件读写操作限制在工作区沙箱内：

### Claude Code

```sh
claude mcp add foffice -- foffice mcp --allow .
```

### 通用 MCP 客户端 JSON 配置

```json
{
  "mcpServers": {
    "foffice": {
      "command": "foffice",
      "args": ["mcp", "--allow", "."]
    }
  }
}
```

### 安装代理技能指南

你也可以为直接在 Shell 中调用 `foffice` 的编程代理输出内置的技能说明：

```sh
foffice skill
```

## 读取 → 编辑 → 对比 → 渲染闭环

编程代理结合 F-Office 时，最佳实践是按以下四个确定性步骤循环协作：

1. **检查结构（`read`）：** 使用 `--format agent` 或 `--format json` 获取块地址（`p1`、`p2`、`t1/r2/c3/p1`）。
2. **执行精准编辑（`edit`）：** 按地址传入包含定向修改的 JSON 列表。未触及的段落、样式、页眉、图片及 XML 部件将原样保留并无损往返。
3. **检查排版影响（`diff`）：** 将编辑后的 `.docx` 与原文件对比，查看哪些页面发生了偏移或溢出。
4. **视觉检查（`convert`）：** 将发生变化的页面渲染为 PNG（或在未指定输出路径时直接通过 MCP `convert` 工具返回图像），让多模态代理能够直观检查最终页面效果。

```sh
# 1. 读取文档结构
foffice read proposal.docx --format json

# 2. 将结构化编辑应用到新文件
foffice edit proposal.docx --out proposal-v2.docx --edits edits.json

# 3. 检查哪些页面发生了变化
foffice diff proposal.docx proposal-v2.docx --outdir diff-check

# 4. 渲染更新后的页面以便视觉检查
foffice convert proposal-v2.docx --to png --pages 1-2 --dpi 144 --outdir preview
```

## 为什么结构化地址至关重要

相比手工重写原始 OOXML XML（这很容易破坏引用关系、样式或编号），编程代理可以直接通过块地址（`t2/r4/c1/p1`）定位内容，使用 `foffice check` 校验输出文档包，并在本地验证精确的视觉还原度。

每次调用都会强制执行有界内存和 XML 深度限制，而 `--allow DIR` 会拒绝任何超出沙箱范围的路径并返回退出码 `16`。
