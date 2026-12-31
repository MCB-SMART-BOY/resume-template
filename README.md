# Resume Template · Typst

[编辑简历](./template.typ) · [调整版式](./resume.typ)

Typst 排版的 A4 中文简历。正文和栏目使用思源黑体，技术名与日期使用 JetBrains Mono，联系方式和行内代码使用 Maple Mono。字体和图标随项目提供，导出的正文可以选中和搜索。

<img src="./assets/resume-preview.png" alt="八爪猫虚拟简历，A4 单页" width="780">

## 生成第一份 PDF

安装 Rust stable，在仓库根目录执行

```sh
cargo xtask build
```

生成 `template.pdf`。直接运行 `cargo run` 或 `make` 也能得到同一份简历。

构建工具依次查找 `TYPST` 指定的程序、项目里的 `.tools/bin/typst` 和系统路径里的 `typst`。都找不到时，Cargo 会在项目的 `.tools/` 中安装 Typst CLI 0.15 系列。首次下载依赖和编译 Typst 需要联网，可能花几分钟。本项目使用 Typst 0.15.1 验证。

已经安装 Typst 时，也可以直接编译

```sh
typst compile --root . --font-path assets/fonts --ignore-system-fonts template.typ
```

## 写自己的简历

复制一份示例，保留公开模板供日后对照。下列命令首次执行即可，已有同名文件时请另选文件名。

```sh
cp -n template.typ personal.typ
cargo xtask watch personal.typ
```

编辑 `personal.typ`，每次保存都会更新同目录的 `personal.pdf`。按 Ctrl+C 退出。个人副本和 PDF 默认由 Git 忽略。照片、证书等资料可以放在同样被忽略的 `archive/` 目录里。

- 在 `resume.with` 中填写姓名、方向和联系方式。可删除不需要的联系方式，或添加 `avatar: "archive/photo.jpg"`。可用图标有 `phone`、`email`、`github`、`link`、`location` 和 `linkedin`。
- 用 `section` 添加栏目，用 `entry` 添加经历。英文标题或日期可以传 `none`。省略 `tech` 即可隐藏技术栈。只放一个标签时用 `tech: ("Rust",)`。
- 用 `+` 编号，用 `*重点*` 设置靛蓝色粗体。标签会按整项换行，正文自动分页。需要手动换页时使用 `#pagebreak()`。

```typst
#section("项目经历", "PROJECTS")

#entry("OctoScope - 开源活动观测台", "2013.09 - 持续维护",
  tech: ("Octo.js", "GitHub API", "WebSocket"),
)

+ *贡献雷达*：聚合提交、议题与合并请求，生成触手分工图。
```

示例已导入以下标记，可以根据文字的作用选择。

| 写法 | 显示效果 |
| --- | --- |
| `#brief[项目背景]` | 项目简介，正文大于 9 pt 时略缩小 |
| `#tech[OctoStudio]` | 深色等宽粗体，突出技术名 |
| `*核心贡献*` | 靛蓝色粗体 |
| `#result[68%]` | 靛蓝色粗体，突出可量化的结果 |

简短的项目索引可以在导入列表里加上 `project`，然后写 `#project("OctoScope", "https://example.org")[开源活动观测台。]`。

## 调整主题

[resume.typ](./resume.typ) 顶部保留原版方格纸与靛蓝配色，`resume` 函数控制字号、间距和边距。默认正文为 10.75 pt。内容多时可在 `resume.with` 中设置 `compact: true`，使用 9 pt 正文、比例标点与较小的间距。也可用 `body-size: 10pt` 单独指定正文字号。

支持在 `resume.with` 里添加 `summary: ([技术方向], [开源贡献])`。要分组列出技能或奖项，可在导入列表中加入 `skills` 和 `awards`。

```typst
#skills(([语言], [#tech[Octolang]、OctoScript]), ([工具], [Git、Docker]))
#awards([2014 年 #result[最佳协作奖]], [2015 年 #result[开源贡献奖]])
```

奖项默认分两栏，设置 `single-column: true` 可以改为单栏。方格是矢量图形，修改 `grid-step`、`grid-weight` 和 `grid-color` 就能调整间距、线宽和颜色。在 `resume.with` 中写 `grid-paper: false` 可以关闭方格。

## 其他命令

| 命令 | 用途 |
| --- | --- |
| `cargo xtask build personal.typ` | 生成个人 PDF |
| `cargo xtask png` | 导出第一页的 192 DPI 预览图 |
| `cargo xtask tools` | 查看构建使用的 Typst 版本 |
| `cargo xtask check` | 检查 Rust 格式、Clippy 和模板编译 |
| `cargo xtask test` | 测试文件名、示例单页渲染及长内容分页 |
| `cargo xtask package` | 在 `target/dist/` 生成可重新构建的 ZIP |
| `cargo xtask release` | 在本机执行检查、测试和打包 |

打包使用明确的文件清单，包含 `template.typ`、由它生成的 PDF 和仓库预览图。分享前请确认这些文件仍是公开示例。命令只生成本地文件。

原来的 `make`、`make check-tools`、`make open`、`make preview` 和 `make clean` 仍可使用。预览打开 PDF。用 `.env` 设置 `SOURCE=personal.typ` 和 `TITLE=个人简历` 可以更改 Make 的默认输入和 PDF 标题。
