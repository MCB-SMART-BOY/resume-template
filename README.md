# Typst 中文简历

一页 A4 的中文简历模板，自带浅色方格纸背景和 Maple Mono 字体。

![中文简历整页预览（虚构示例）](./assets/resume-preview.png)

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

安装 Git 后，即可从 [resume-template 的 main 分支](https://github.com/MCB-SMART-BOY/resume-template/tree/main) 同步模板、字体和公开示例。更新会保留自己的 `README.md`、`personal/`、`resume.png` 和 `resume.pdf`。想先看变更，运行 `cargo xtask update --check`。

本地模板有改动时，命令会列出冲突并停止。更新只修改工作区，不会提交或推送。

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

描述列表中的半角冒号用于分隔标题和正文。旧写法 `- #lead[事件去重]正文` 仍可用，改成 `/ 事件去重: 正文` 即可去掉圆点并对齐。

没有短标题的并列项用 `-`，有先后顺序的步骤用 `+`。用 `#key[技术方法]` 加粗关键词，`#result[成果]` 突出结果。

</details>

<details>
<summary>构建、检查与分享</summary>

首次构建可能需要联网。项目优先使用 `TYPST` 指定的程序、`.tools/bin/typst` 或系统中的 Typst，找不到时通过 Cargo 安装。字体随模板提供。首次添加或移除照片后，请重启 `watch`。

| 命令 | 用途 |
| --- | --- |
| `cargo xtask check` | 检查 Rust 代码、运行测试并试排，保留原 PDF |
| `cargo xtask png` | 导出首页图片 |
| `cargo xtask release` | 检查通过后，更新个人简历 `resume.pdf` 和预览图 `resume.png` |
| `cargo xtask package` | 用公开示例生成 `target/dist/resume-template-typst.zip` |
| `cargo xtask help` | 查看全部命令 |

在私有仓库的 `README.md` 里写入 `[![个人简历](./resume.png)](./resume.pdf)`，即可展示预览图，点击图片打开 PDF。Git 默认忽略新建的个人资料、个人 PDF 和预览图。

分享模板请使用 `package` 生成的 ZIP，包内使用独立的快速上手说明和虚构示例。维护模板时，增删源码文件请同步修改[打包与更新清单](./crates/bundle/files.txt)。

</details>

## 许可与致谢

模板的原创代码、文档与示例采用 [MIT 许可证](./LICENSE)。字体和图标沿用各自的许可，详见[素材来源与授权说明](./assets/NOTICE.txt)。你的个人资料和照片仍由你决定如何使用。

本项目源自 [suzmii/resume-template](https://github.com/suzmii/resume-template)，沿用了原作的配色与方格纸设计，现已使用 Rust 和 Typst 重新实现并独立维护。
