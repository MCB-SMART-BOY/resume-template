# Resume Template · Typst

[查看示例 PDF](./template.pdf) · [编辑简历](./template.typ) · [调整版式](./resume.typ)

一页 A4 的中文简历模板。正文使用 8.25 pt 思源宋体和 JetBrains Mono，标题使用思源黑体，联系方式、项目简介中的西文与行内代码使用 Maple Mono。字体和图标随项目提供，PDF 里的文字可以选中和搜索。

下图中的八爪猫、项目和业绩均为虚构，用于展示长短不同的项目简介、列表和双栏奖项。

<img src="./assets/resume-preview.png" alt="八爪猫虚拟简历，A4 单页" width="780">

## 生成第一份 PDF

安装 Rust stable，在仓库根目录执行

```sh
cargo xtask build
```

更新仓库根目录的 [template.pdf](./template.pdf)。直接运行 `cargo run` 或 `make` 也能得到同一份简历。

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

编辑 `personal.typ`，每次保存都会更新同目录的 `personal.pdf`。按 Ctrl+C 退出。Git 跟踪公开示例 `template.typ`、`template.pdf` 和预览图，默认忽略个人副本、其他 PDF 和 `archive/` 目录。个人照片可以放在 `archive/photo.jpg`。

### 页首

在 `resume.with` 中填写 `name` 和 `contacts`。联系方式排在姓名右侧，末端与摘要底纹右边缘对齐。`contact` 支持 `phone`、`email`、`github`、`link`、`location` 和 `linkedin`。将 `avatar` 改为自己的照片路径，或删掉这一行以使用全部宽度。摘要 `summary`、教育信息和技术能力共用两列，每行按 `([标签], [说明])` 填写。

### 栏目与项目

每个 `section` 包含一组条目。项目标题 `title` 和简介 `intro` 左对齐，贡献要点使用 `-` 开头，换行后与首行文字对齐。简介和日期 `date` 都可以省略。

```typst
#section("项目与开源经历", "PROJECTS & OPEN SOURCE")[
  #entry(
    title: [#link("https://example.com/inkmq")[InkMQ] · 消息队列],
    intro: [为经常离线的海上浮标开发消息队列。],
  )[
    - 将采样数据写入本地日志，信号恢复后批量上报。
    - 用#key[滑动窗口]控制在途消息数量，预留带宽传输低电量告警。
  ]
]
```

- `#key[核心方法]` 使用深色粗体。`#result[主要成果]` 和 `*重点*` 使用靛蓝粗体。`#note[补充说明]` 使用灰色常规字重。
- `details` 用于教育信息，`skills` 用于技术能力。摘要和技能标签左侧的靛蓝竖线对齐，每项技能的标签带有独立浅蓝底纹。
- `awards` 默认分两栏，每项写作 `("2014 年", [开源社区 #result[年度贡献者]])`，设置 `single-column: true` 可以改为单栏。
- 旧版的 `#entry("项目名", "日期", tech: ("Rust",))`、`tags`、`project`、`tech` 和 `brief` 仍可使用。按需从 `resume.typ` 导入。

## 调整版式

示例启用 `one-page: true`。超出一页时，编译器会提示调整内容或间距。需要多页时，在 `resume.with` 中设置 `one-page: false`。可通过 `body-size: 9pt` 单独指定正文字号，或用 `compact: false` 切换到 10.75 pt 正文和较宽的页边距。

[resume.typ](./resume.typ) 顶部的 `tab-stop` 控制缩进。`grid-step`、`grid-weight` 和 `grid-color` 控制方格间距、线宽和颜色。Typst 以 384 DPI 生成方格纸背景。用 `grid-paper: false` 可关闭网格。

## 其他命令

| 命令 | 用途 |
| --- | --- |
| `cargo xtask build personal.typ` | 生成个人 PDF |
| `cargo xtask png` | 导出第一页的 192 DPI 预览图 |
| `cargo xtask tools` | 查看构建使用的 Typst 版本 |
| `cargo xtask check` | 检查 Rust 格式、Clippy 和模板编译 |
| `cargo xtask test` | 检查单页渲染、页首对齐、项目缩进和长内容分页 |
| `cargo xtask package` | 在 `target/dist/` 生成可重新构建的 ZIP |
| `cargo xtask release` | 在本机执行检查、测试和打包 |

打包只使用 [文件清单](./crates/bundle/src/main.rs) 中的公开示例、字体和构建文件。更新公开示例后，运行 `cargo xtask png`，将 `template.png` 复制到 `assets/resume-preview.png`，再运行 `cargo xtask release`。提交前检查示例 PDF 和预览图中没有个人资料。

原来的 `make`、`make check-tools`、`make open`、`make preview` 和 `make clean` 仍可使用。预览打开 PDF。用 `.env` 设置 `SOURCE=personal.typ` 和 `TITLE=个人简历` 可以更改 Make 的默认输入和 PDF 标题。
