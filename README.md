# Typst 中文简历

一页 A4 的中文简历模板，自带浅色方格纸背景和 Maple Mono 字体。

[![中文简历整页预览（虚构示例）](./assets/resume-preview.png)](./template.pdf)

## 开始使用

安装 Rust stable，在项目根目录运行

```sh
cargo xtask init    # 已有 personal/ 时跳过
cargo xtask watch
```

打开 **`resume.pdf`**，对照 [示例](./example/) 修改下面的文件。保存后 PDF 会自动更新。只想导出一次时，运行 `cargo xtask build`。

```text
personal/
├── profile.typ      姓名、联系方式和页首摘要
├── education.typ    教育背景
├── skills.typ       技术能力
├── projects.typ     开源项目与工程实践
├── awards.typ       竞赛与荣誉
└── photo.jpg        证件照（可选）
```

## 更新模板

```sh
cargo xtask update
```

安装 Git 后，在个人仓库或解压目录里运行上面的命令，就能从 [模板的 main 分支](https://github.com/MCB-SMART-BOY/resume-template/tree/main) 同步源码、字体和公开示例。先看变更可用 `cargo xtask update --check`。更新后运行 `cargo xtask release` 重新生成简历。

更新保留 `personal/`、`README.md`、`resume.pdf` 和 `resume.png`，也会保留你自行替换或删除的公开预览图。模板源码有本地修改时，命令会列出冲突并停止。更新只修改工作区，不会暂存、提交或推送。

<details>
<summary>如何调整版式和突出项目成果</summary>

在 `personal/profile.typ` 的 `profile` 中调整字号和栏目顺序。保留五个资料文件，修改 `sections` 即可排序或隐藏栏目。

```typst
sections: ("education", "skills", "projects", "awards"),
body-size: 8.5pt,    // 示例字号，省略时紧凑版用 8.25pt
grid-paper: false,   // 关闭方格纸
one-page: false,     // 允许分页
```

页首摘要、教育背景、技术能力和项目贡献共用两列。短标题建议用四个汉字，模板自动添加直角引号和全角冒号。前三栏只填标题文字，如 `[技术方向]`、`[主修课程]`。

在 [教育背景](./example/education.typ) 中，用 `#section` 的 `aside` 把学校、专业和在读时间放在标题右侧。

[项目经历](./example/projects.typ) 可以按主题分组。项目名和简介左对齐，`subtitle` 补充项目说明，`role` 把身份放在右侧。这两个字段都可省略。

```typst
#entry(
  title: [OctoScope],
  subtitle: [开源活动观测台],
  role: [项目负责人],
  intro: [为开源社区开发跨仓库协作看板。],
)[
  / 事件去重: 过滤 Webhook 的重复投递，定期补采遗漏事件。
  / 断线恢复: 重连后先补齐缺失的消息，再接收实时推送。
]
```

描述列表中的半角冒号分隔短标题和正文。用 `#entry([项目名])[正文]` 也能写一个简短的项目。日期可以单独写成 `date: [2025 – 2026]`。

短标题行按 `([标题], [正文])` 填写，获奖记录按 `([日期], [荣誉])` 填写。多填、漏填或拼错参数时，编译会提示具体问题。

没有短标题的并列项用 `-`，有先后顺序的步骤用 `+`。用 `#key[技术方法]` 加粗关键词，`#result[成果]` 突出结果。

</details>

<details>
<summary>构建、检查与分享</summary>

首次构建可能需要联网。项目优先使用 `TYPST` 指定的程序、`.tools/bin/typst` 或系统中的 Typst，找不到时通过 Cargo 安装。字体随模板提供。首次添加或移除照片后，请重启 `watch`。

| 命令 | 用途 |
| --- | --- |
| `cargo xtask check` | 检查 Rust 代码、运行测试并试排，保留原 PDF |
| `cargo xtask png` | 导出首页图片 |
| `cargo xtask test` | 运行 Rust 测试和 Typst 排版断言 |
| `cargo xtask release` | 检查并生成 `resume.pdf` 和 `resume.png`。没有 `personal/` 时生成公开示例和 ZIP |
| `cargo xtask package` | 用公开示例生成 `target/dist/resume-template-typst.zip` |
| `cargo xtask help` | 查看全部命令 |

在私有仓库的 `README.md` 里写入 `[![个人简历](./resume.png)](./resume.pdf)`，即可展示预览图，点击图片打开 PDF。Git 默认忽略新建的个人资料、个人 PDF 和预览图。

分享模板请使用 `package` 生成的 ZIP。即使已有个人资料，包内仍使用独立的快速上手说明和虚构示例。

</details>

<details>
<summary>维护模板</summary>

个人仓库保留完整源码，通过 `cargo xtask update` 同步。只修改简历内容时，编辑 `personal/` 即可。

- [template.typ](./template.typ) 选择个人资料或公开示例。[resume.typ](./resume.typ) 提供资料文件导入的组件，导入路径仍是 `/resume.typ`。
- [theme/](./theme/) 负责排版。字号、颜色和间距集中在 [styles.typ](./theme/styles.typ)，页首、方格纸和项目条目各有独立文件。
- [xtask/](./xtask/) 处理编译、检查、发布和同步。[crates/bundle/](./crates/bundle/) 管理公开文件范围和 ZIP 内容。增删源码时请同步修改[文件清单](./crates/bundle/files.txt)。

工作区直接编译仓库里的 Typst 源码。旧的 `resume-template` Cargo 依赖和 `@local` 导入方式已移除。使用 `personal/` 的项目直接运行更新命令即可。

</details>

## 许可与致谢

模板的原创代码、文档与示例采用 [MIT 许可证](./LICENSE)。字体和图标沿用各自的许可，详见[素材来源与授权说明](./assets/NOTICE.txt)。你的个人资料和照片仍由你决定如何使用。

本项目源自 [suzmii/resume-template](https://github.com/suzmii/resume-template)，沿用了原作的配色与方格纸设计，现已使用 Rust 和 Typst 重新实现并独立维护。
