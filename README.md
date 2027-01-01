# Typst 中文简历

一页 A4，浅色方格纸，内置 Maple Mono、思源字体和图标。保存即预览，导出前自动检查页数，更新模板时保留个人资料。

[下载模板 v0.1.1](https://github.com/MCB-SMART-BOY/resume-template/releases/download/v0.1.1/resume-template-typst-v0.1.1.zip)　·　[查看 PDF](./template.pdf)　·　[快速开始](#快速开始)　·　[交给智能体](#交给智能体)

[![中文简历整页预览，点击打开示例 PDF](./assets/resume-preview.png)](./template.pdf)

## 快速开始

下载 ZIP 并解压，在含有 `Cargo.toml` 的目录打开终端。无需 Fork。先用 [rustup](https://rustup.rs/) 安装 Rust stable，安装后重新打开终端。

```sh
cargo xtask init
cargo xtask watch
```

**打开根目录的 `resume.pdf`，在 `personal/profile.typ` 把「八爪猫」改成你的名字。** 保存后 PDF 会重新编译。继续编辑时只需运行 `cargo xtask watch`，按 `Ctrl+C` 停止。

首次运行需要联网下载依赖。找不到 Typst 时，首次编译会通过 Cargo 安装到 `.tools/`。想节省编译时间，可预装 [Typst CLI](https://github.com/typst/typst/releases) 0.15.x。字体无需手动安装。

<details>
<summary>想要图中的完整示例、用 Git 克隆，或直接用 Typst 编译？</summary>

默认 `init` 提供 3 个项目、4 项技能和 2 项荣誉，给你留出填写空间。想从完整示例开始，首次运行 `cargo xtask init --full`。两种方式都保留已有 `personal/`。预览里的插画只用于公开示例。

如已安装 [Git](https://git-scm.com/downloads)，也可以克隆源码。进入目录后按上面的步骤初始化。

```sh
git clone https://github.com/MCB-SMART-BOY/resume-template.git resume
cd resume
```

只使用 Typst 时，将整个 `example/` 复制为同级的 `personal/`，保留原始示例。在项目根目录运行下面的命令。要加照片，请在 `template.typ` 前插入 `--input photo=/personal/photo.jpg`。

```sh
typst compile --root . --ignore-system-fonts --font-path assets/fonts --input personal=true template.typ resume.pdf
```

</details>

## 交给智能体

用支持项目指令的智能体打开解压目录，粘贴下面这句话，再附上你的资料。无需安装全局技能或额外配置服务。

> 请读 AGENTS.md。根据这些材料做一页中文简历，用于研究生面试。保留我的真实贡献，缺失的事实集中问我。检查示例残留和排版，最后只在本地导出 PDF。

已经有简历时也可以说「从面试官角度，给我三条最值得改的建议，只点评，先别动文件」。

[AGENTS.md](./AGENTS.md) 负责引导，三个[项目技能](./.agents/skills/)按需处理取舍、目标和验证。`cargo xtask review` 在本地试排个人简历，按文件和行号提示可能沿用的示例。命中时返回非零，请自己核实，正常导出仍可用。材料交给智能体前请确认所用客户端的数据处理方式。

## 填写简历

只需编辑 `personal/`，表格中的链接指向对应示例。示例内容均为虚构，请逐项替换，删去用不到的条目。首次添加或移除照片后，请重启 `watch`。

| 文件 | 填写内容 |
| --- | --- |
| [profile.typ](./example/profile.typ) | 姓名、联系方式、页首摘要和版式 |
| [education.typ](./example/education.typ) | 学校、专业、时间、课程和实践 |
| [skills.typ](./example/skills.typ) | 技能分类与说明 |
| [projects.typ](./example/projects.typ) | 项目、实习或研究经历 |
| [awards.typ](./example/awards.typ) | 日期与奖项 |
| `photo.jpg` | 可选证件照，省略时页首自动铺满 |

<details>
<summary>填写姓名、联系方式和摘要</summary>

下面的代码可**整体替换** `personal/profile.typ`。已有字段直接改值，避免重复添加 `body-size` 等同名字段。

```typst
#import "/resume.typ": contact, key

#let profile = (
  name: "张三",
  body-size: 8.5pt,
  contacts: (
    contact("phone", "13800000000"),
    contact("email", "name@example.com", url: "mailto:name@example.com"),
    contact("github", "username", url: "https://github.com/username"),
  ),
  summary: (
    ([技术方向], [Rust 系统软件、数据库与分布式系统]),
    ([开源成果], [参与维护 #key[Example] 开源项目]),
  ),
)
```

`contact` 的第一个参数对应图标，可用 `phone`、`email`、`github`、`link`、`location` 或 `linkedin`。第二个参数是显示文字，`url` 可省略。电话、邮箱和网址写在双引号内。

</details>

<details>
<summary>写项目和实习经历，标记技术重点与成果</summary>

下面的代码可**整体替换** `personal/projects.typ`。增加项目时只复制 `#entry(...) [...]` 这一块，放到同一个 `#section` 内。副标题、身份、日期和简介都可以省略。

```typst
#import "/resume.typ": section, entry, key, result

#section("项目经历", "PROJECTS")[
  #entry(
    title: [#link("https://example.org")[观测台]],
    subtitle: [开源活动看板],
    role: [项目负责人],
    date: [2025 – 2026],
    intro: [按仓库汇总社区动态，帮助维护者跟进待处理的请求。],
  )[
    / 事件去重: 用 #key[事件编号] 识别重复投递，定时补采缺失记录。
    / 断线恢复: 重连后先补齐历史记录，再接收实时推送，实现 #result[断点续传]。
  ]
]
```

用 `/ 短标题: 正文` 排出「短标题」与全角冒号，源码中写半角冒号。四个汉字的标题会与其他栏目对齐。普通并列项可用 `-`，顺序步骤用 `+`。为项目添加技术标签可在 `#entry` 内填写 `tech: ("Rust", "SQLite"),`。

</details>

<details>
<summary>填写教育、技能与奖项，处理特殊字符</summary>

- 教育背景用 `#section` 的 `aside` 在右侧填写学校、专业和日期。课程用 `#details`，技术能力用 `#skills`，每行都写成 `([短标题], [正文]),`。
- 奖项写成 `("2026 年", [奖项名称]),`。改为单列时，在 `#awards(` 后加入 `single-column: true,`。
- `#key[技术方法]` 加粗关键词，`#result[成果]` 用主题色突出成果。使用前在文件顶部的 `#import "/resume.typ"` 导入列表里补上所需组件。
- 方括号里的 `#` 和 `@` 有特殊含义，普通文字中可写 `C\#` 和 `name\@example.com`。行内代码用反引号包围，如 `` `no_std` ``。用 `//` 注释一行。

</details>

<details>
<summary>调整栏目顺序、字号、方格纸或页数</summary>

在 `personal/profile.typ` 的 `#let profile = (...)` 内修改下表中的字段。每个字段只保留一次。

| 想做什么 | 字段写法 |
| --- | --- |
| 调整栏目、隐藏奖项 | `sections: ("education", "skills", "projects"),` |
| 调整正文 | `body-size: 8.25pt,` |
| 改用宽松排版 | `compact: false,` |
| 关闭方格纸 | `grid-paper: false,` |
| 允许多页 | `one-page: false,` |
| 在姓名下补充方向 | `role: [研究方向 · 数据库系统],` |
| 隐藏摘要或联系方式 | `summary: (),` 或 `contacts: (),` |
| 指定照片或隐藏照片 | `avatar: "/personal/photo.jpg",` 或 `avatar: none,` |
| 设置 PDF 文档标题 | `title: "张三 · 个人简历",` |

默认栏目依次为 `education`、`skills`、`projects`、`awards`。隐藏栏目后仍需保留五个资料文件。只保留一个栏目时注意末尾的逗号，例如 `sections: ("projects",),`。

示例使用 8.5 pt。删除 `body-size` 字段后，紧凑版使用 8.25 pt，宽松版使用 10.75 pt。

</details>

## 导出简历

只要 PDF，运行 `cargo xtask build`。要同时生成投递用的 **`resume.pdf`** 和首页预览 **`resume.png`**，停止监听后运行

```sh
cargo xtask release
```

个人导出在本地完成，检查资料和排版。编译失败会保留原成品。投递前请确认虚构的联系方式、链接和项目均已替换。

## 更新模板

安装 [Git](https://git-scm.com/downloads) 后，在解压目录或个人仓库中运行

```sh
cargo xtask update --check
cargo xtask update
cargo xtask release
```

第一条只查看变化。第二条从 [main](https://github.com/MCB-SMART-BOY/resume-template/tree/main) 同步源码、字体和公开示例，保留 `personal/`、`README.md`、`resume.pdf`、`resume.png` 和自定义公开预览图。最后一条重新生成个人成品。更新不会自动提交或推送。

**智能体文件独立更新。** 新版 ZIP 和克隆的源码已包含技能。v0.1.0 用户先运行上面的模板更新命令。确认要安装或更新项目指令时运行 `cargo xtask agents`，用 `cargo xtask agents --check` 离线核对。只处理公开清单中的入口和技能，保留其他技能。遇到同名自定义文件会停止。GitHub Actions 只在公开仓库维护。

<details>
<summary>如何备份到自己的私有仓库？</summary>

**Git 默认忽略新建的个人资料和成品。** 如需同步到其他设备，先将项目放在自己的私有仓库，运行 `git remote -v` 确认推送地址。克隆公开模板后，`origin` 最初仍指向公开模板。

确认目标仓库为私有后，可主动跟踪所需文件。没有照片时跳过第二行。提交前用 `git diff --cached --name-only` 核对文件。

```sh
git add -f -- personal/*.typ resume.pdf resume.png
git add -f -- personal/photo.jpg
```

在自己的 `README.md` 中写入 `[![个人简历](./resume.png)](./resume.pdf)`，即可点击预览图打开 PDF。个人仓库可使用独立的远端地址，模板更新始终从公开上游读取。

</details>

## 常见问题

<details>
<summary>为什么编译后还是八爪猫，或者只看到空白页？</summary>

先运行 `cargo xtask doctor` 看当前资料来源。没有 `personal/` 时默认生成公开示例 `template.pdf`。初始化后直接运行 `cargo xtask build`，打开 `resume.pdf`。显式指定 `template.typ` 会选择公开示例。`resume.typ` 是组件入口，栏目文件也无需单独编译。

</details>

<details>
<summary>内容超过一页，或者出现了旧版 PDF？</summary>

运行 `cargo xtask doctor` 查看试排结果。先移除未替换的示例项目，检查是否意外重复了一段内容，再调整字号或开启多页。遇到编译错误时，原 PDF 可能仍能打开，请以终端最后一次成功消息为准。

</details>

<details>
<summary>字体不对、照片没显示，或者首次构建卡住了？</summary>

`cargo xtask doctor` 会检查工具和字体，找到 Typst 后还会在内存中试排。编译器依次查找 `TYPST` 指定的程序（相对路径从项目根目录算起）、`.tools/bin/typst` 和系统 Typst。首次自动安装可能较慢，可提前安装后重新打开终端。

请确认文件名为 `personal/photo.jpg`，检查 `avatar` 是否覆盖默认路径，再重启监听。编辑器单独预览时也需要指定字体目录和个人资料输入。

</details>

<details>
<summary>更新提示本地修改，该怎么办？</summary>

先备份列出的文件，将可配置的内容移到 `personal/profile.typ`。需要保留自定义源码时，在新目录解压新版模板，复制自己的 `personal/`，确认可编译后再逐项合入修改。重复运行 `init` 会保留已有资料。

</details>

<details>
<summary>更多命令与模板维护</summary>

| 命令 | 用途 |
| --- | --- |
| `cargo xtask help` | 查看命令，子命令支持 `--help` |
| `cargo xtask doctor` | 检查环境和资料，不自动安装 Typst |
| `cargo xtask tools` | 查看 Typst 版本，缺失时自动安装 |
| `cargo xtask png` | 导出 192 ppi 的首页预览 |
| `cargo xtask check` | 检查格式、Clippy、测试和当前简历排版 |
| `cargo xtask test` | 运行工作区测试与排版断言 |
| `cargo xtask package` | 从公开示例生成 `target/dist/resume-template-typst.zip` |

没有 `personal/` 时，`release` 会执行完整检查并生成公开 PDF、预览图和 ZIP。工程检查与测试需要 Git。分享模板请使用 `package` 生成的 ZIP，包中使用独立说明和虚构示例。

[template.typ](./template.typ) 选择资料，[resume.typ](./resume.typ) 导出组件，[theme/](./theme/) 负责排版。增删公共源码时更新[文件清单](./crates/bundle/files.txt)。示例中由 `// region full` 和 `// endregion full` 围出的条目仅在完整起稿中保留。

</details>

<details>
<summary>三平台测试和 GitHub Release 怎样运行？</summary>

[GitHub Actions](https://github.com/MCB-SMART-BOY/resume-template/actions/workflows/ci.yml) 在推送 `main`、向 `main` 提交拉取请求、推送版本标签或手动触发时运行。Linux、Windows 和 macOS 各自用 Rust stable 和经 SHA-256 校验的 Typst 0.15.1 检查代码、技能、排版与更新逻辑，并解压 ZIP 实测起稿和导出。

维护者修改项目技能后，核对入口与各技能文件，只用审核过的公开内容更新 [SHA-256 清单](./crates/bundle/agents.sha256)。本地先运行 `cargo xtask agents --check`、`cargo xtask check` 和 `cargo xtask package`。

发布前同步修改工作区版本、`Cargo.lock` 和首页下载链接。等 `main` 对应提交的三平台测试全部通过，再向公开仓库推送与版本一致的 `vX.Y.Z` 标签。标签运行会重新测试，确认提交属于 `main`。通过后由独立的发布任务上传已实测的 `resume-template-typst-vX.Y.Z.zip` 并核对摘要。普通提交、拉取请求和手动运行没有发布权限。

</details>

## 许可与致谢

原创代码、文档与示例采用 [MIT 许可证](./LICENSE)。字体和图标沿用各自的许可，详见[素材来源与授权说明](./assets/NOTICE.txt)。个人资料和照片由你自行决定如何使用。

本项目源自 [suzmii/resume-template](https://github.com/suzmii/resume-template)，沿用了原作的配色与方格纸设计，现已使用 Rust 和 Typst 重新实现并独立维护。
