# Resume Template · Typst

一套可以直接填写的中文简历模板。Typst 负责排版，Cargo 管理构建、检查与打包。默认使用一页 A4、8.25 pt 正文、靛蓝色标题和浅色方格纸背景。

## 已经有个人资料

如果根目录里已有 `personal/`，在本项目中运行

```sh
cargo xtask watch
```

打开根目录的 **`resume.pdf`**。修改 `personal/` 中的内容或 `theme/` 中的样式，保存后就会重新编译。按 Ctrl+C 结束监听。只想导出一次时，运行 `cargo xtask build`。

## 第一次使用

安装 Rust stable，下载或克隆这份模板源码。在项目根目录运行

```sh
cargo xtask init
cargo xtask watch
```

`init` 用 [example/](./example/) 里的虚构资料创建五个可编辑文件。只需运行一次，已有的 `personal/` 不会被覆盖。把示例信息替换成自己的资料，按需添加一张证件照。

```text
personal/
├── profile.typ      姓名、联系方式、页首摘要和个人排版选项
├── education.typ    教育背景
├── skills.typ       技术能力
├── projects.typ     项目与开源经历
├── awards.typ       奖项与竞赛
└── photo.jpg        可选的证件照
```

日常只需要这一份项目。个人资料、模板、字体和构建工具都在当前目录中。首次构建可能需要联网下载 Rust 依赖和 Typst CLI。

## 填写内容

- [profile.typ](./example/profile.typ) 定义 `profile`。联系方式支持 `phone`、`email`、`github`、`link`、`location` 和 `linkedin`。摘要每行写成 `([标签], [说明])`。
- [education.typ](./example/education.typ) 和 [skills.typ](./example/skills.typ) 共用两列布局。标签、说明与页首摘要自动对齐。
- [projects.typ](./example/projects.typ) 的项目标题和简介左对齐。贡献要点以 `-` 开头，长句自然换行。
- [awards.typ](./example/awards.typ) 默认双栏排列。给 `awards` 传入 `single-column: true` 可切换到单栏。

构建时会自动查找 `personal/photo.jpg`。没有照片时，页首会占满可用宽度。首次添加或移除照片后，重新启动 `watch`。替换已有照片时可直接保存。

五个 Typst 文件都要保留。缺少文件时构建会提示具体路径。若某一栏不需要显示，可以将该文件留空，或在 `profile` 里设置 `sections`。

### 添加一个项目

把条目放进 `personal/projects.typ` 的 `#section(...)[...]` 内。

```typst
#entry(
  title: [#link("https://example.com/inkmq")[InkMQ] · 消息队列],
  intro: [为经常离线的海上浮标开发消息队列。],
)[
  - 将采样数据写入本地日志，信号恢复后批量上报。
  - 用#key[滑动窗口]控制在途消息数量，预留带宽传输低电量告警。
]
```

`intro` 与 `date` 都可以省略。`#key[技术方法]` 使用深色粗体，`#result[成果]` 和 `*重点*` 使用靛蓝粗体，`#note[补充说明]` 使用灰色常规字重。

### 调整个人版式

在 `personal/profile.typ` 的 `profile` 字典里按需添加设置。以下各项可以独立使用。

| 字段 | 效果 |
| --- | --- |
| `sections: ("education", "projects", "skills", "awards"),` | 按文件名指定栏目顺序，省略某个名称即可隐藏对应栏目 |
| `title: "个人简历",` | 修改 PDF 元数据中的标题 |
| `body-size: 9pt,` | 自定义正文字号 |
| `grid-paper: false,` | 关闭方格纸背景 |
| `one-page: false,` | 允许自动分页，默认超出一页时会报错 |
| `compact: false,` | 使用更大的默认字号、页边距和栏目间距 |

## 常用命令

| 命令 | 用途 |
| --- | --- |
| `cargo xtask build` | 生成当前简历。已有个人资料时生成 `resume.pdf`，否则生成公开示例 `template.pdf` |
| `cargo xtask watch` | 监听当前简历和主题的修改 |
| `cargo xtask png` | 导出第一页。个人图片为 `resume.png`，公开示例更新 README 预览图 |
| `cargo xtask check` | 检查格式、Clippy、自动化测试和当前简历，保留原 PDF |
| `cargo xtask test` | 测试初始化保护、输出路径、排版对齐、分页和打包清单 |
| `cargo xtask release` | 通过检查后更新个人 PDF。没有个人资料时发布本地公开模板包 |
| `cargo xtask package` | 只从公开示例和模板源码生成 `target/dist/resume-template-typst.zip` |
| `cargo xtask tools` | 显示 Typst 版本 |

上述命令都在本机运行。编译器按顺序查找 `TYPST` 指定的程序、`.tools/bin/typst` 和系统中的 `typst`，都不可用时由 Cargo 安装到 `.tools/`。排版使用[随附字体](./assets/fonts/)，示例在 Typst 0.15.1 下验证。

## 保存与分享

**个人信息只填在 `personal/` 里。** Git 默认忽略新建的个人资料和个人 PDF。需要在自己的私有仓库中备份时，先确认仓库可见性和远端地址，再明确添加要保存的文件。已跟踪的个人文件会继续正常记录修改。

`example/`、`theme/`、项目说明和构建代码都属于公开模板。分享模板请使用 `cargo xtask package` 生成的 ZIP。打包时会重新编译公开示例，并且只收录[清单](./crates/bundle/src/lib.rs)中的源码、字体和示例资源。

## 模板维护

[template.typ](./template.typ) 组织栏目，[resume.typ](./resume.typ) 导出排版组件。个人资料与示例使用相同的入口和主题。修改模板后在当前项目中重新编译即可查看效果。

| 文件 | 用途 |
| --- | --- |
| [theme/styles.typ](./theme/styles.typ) | 配色、字体、字号、缩进、标签宽度与网格参数 |
| [theme/components.typ](./theme/components.typ) | 栏目、项目、技能标签、文字强调和双栏奖项 |
| [theme/header.typ](./theme/header.typ) | 姓名、联系方式、照片和摘要的位置 |
| [theme/document.typ](./theme/document.typ) | A4 页面、方格纸、标题、列表和单页检查 |

如需单独查看虚构示例，运行 `cargo xtask build template.typ`。使用旧版独立入口的简历也可以指定源文件，例如 `cargo xtask build personal/resume.typ`。

![八爪猫公开示例，包含教育背景、技术能力、项目与开源经历和奖项](./assets/resume-preview.png)
