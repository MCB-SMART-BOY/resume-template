# Resume Template · Typst

[查看示例 PDF](./template.pdf) · [浏览示例内容](./content/) · [调整主题](./theme/styles.typ)

一页 A4 的中文简历模板，使用 8.25 pt 正文、靛蓝色标题标记和浅色方格纸背景。Typst 负责排版，Rust 通过 Cargo 完成构建、检查与打包。模板随附字体、图标和一份虚构的「八爪猫」简历。

## 开始写简历

安装 Rust stable，下载或克隆本仓库，在项目根目录运行

```sh
cargo xtask init
cargo xtask watch personal/resume.typ
```

第一条命令只需执行一次。它把简历入口和五个内容文件复制到 `personal/`，已有目录会原样保留。第二条命令生成 **`personal/resume.pdf`**，保存修改后自动更新，按 Ctrl+C 退出。只需导出一次时，运行 `cargo xtask build personal/resume.typ`。

**请在 `personal/content/` 中填写个人资料。** 这个目录和个人 PDF 默认由 Git 忽略。根目录下的 [content/](./content/)、[template.pdf](./template.pdf) 和预览图用于公开示例，会随仓库和 ZIP 分发。

![八爪猫简历示例，依次展示页首摘要、教育背景、技术能力、项目与开源经历、奖项与竞赛](./assets/resume-preview.png)

## 编辑内容

[template.typ](./template.typ) 是公开示例入口。初始化后，在 `personal/resume.typ` 中移动 `#include` 即可调整栏目顺序。正文和样式分别维护。

| 个人文件 | 修改内容 | 示例 |
| --- | --- | --- |
| `personal/content/profile.typ` | 姓名、联系方式、照片路径、技术方向与开源成果 | [页首](./content/profile.typ) |
| `personal/content/education.typ` | 学校、专业、日期和课程 | [教育背景](./content/education.typ) |
| `personal/content/skills.typ` | 分类标签和技能说明 | [技术能力](./content/skills.typ) |
| `personal/content/projects.typ` | 项目标题、链接、简介和贡献要点 | [项目与开源经历](./content/projects.typ) |
| `personal/content/awards.typ` | 年份、竞赛和奖项 | [奖项与竞赛](./content/awards.typ) |

### 页首与照片

把照片放到 `personal/photo.jpg`，在 `profile.typ` 里写 `avatar: "/personal/photo.jpg",`。开头的 `/` 指向 Typst 项目根目录。删去 `avatar` 这一行，页首就会使用全部宽度。

要修改 PDF 的文档标题，在 `personal/content/profile.typ` 的 `name` 下一行添加 `title: "个人简历",`。这个字段只影响 PDF 元数据。

`contact` 支持 `phone`、`email`、`github`、`link`、`location` 和 `linkedin`。联系方式位于姓名右侧，末端对齐摘要底纹的右边缘。摘要、教育和技能共用两列，每行按 `([标签], [说明])` 填写。

### 添加项目

将下面的条目放到 `projects.typ` 的 `#section(...)[...]` 内。标题与简介左对齐，贡献要点用 `-` 开头。长句自然换行，续行与第一行文字对齐。

```typst
#entry(
  title: [#link("https://example.com/inkmq")[InkMQ] · 消息队列],
  intro: [为经常离线的海上浮标开发消息队列。],
)[
  - 将采样数据写入本地日志，信号恢复后批量上报。
  - 用#key[滑动窗口]控制在途消息数量，预留带宽传输低电量告警。
]
```

- `intro` 和 `date` 可省略。需要日期时，在 `title` 后添加 `date: "2014.03 - 2014.08",`。
- `#key[技术方法]` 使用深色粗体，`#result[成果]` 和 `*重点*` 使用靛蓝粗体，`#note[补充说明]` 使用灰色常规字重。
- `awards` 默认分两栏，每项写作 `("2014 年", [开源社区 #result[年度贡献者]])`。设置 `single-column: true` 可切换到单栏。

## 调整版式

在 `personal/resume.typ` 的 `resume.with(...)` 中设置个人版式。修改 `theme/` 下的文件会同时影响个人副本和公开示例。

| 参数 | 效果 |
| --- | --- |
| `one-page: true` | 示例默认启用单页检查，超出一页时编译报错。改为 `false` 可自动分页 |
| `grid-paper: false` | 关闭方格纸背景 |
| `body-size: 9pt` | 自定义正文字号 |
| `compact: false` | 使用 10.75 pt 正文、更宽的页边距和较大的栏目间距 |

| 主题文件 | 职责 |
| --- | --- |
| [theme/styles.typ](./theme/styles.typ) | 配色、字体、字号、缩进、标签列宽与网格参数 |
| [theme/components.typ](./theme/components.typ) | 栏目、条目、强调、技能标签和双栏奖项 |
| [theme/header.typ](./theme/header.typ) | 姓名、联系方式、照片和摘要的相对位置 |
| [theme/document.typ](./theme/document.typ) | A4 页面、384 DPI 方格纸背景、标题层级、列表和单页检查 |

中文正文使用思源宋体，标题和项目简介使用思源黑体。西文正文使用 JetBrains Mono，联系方式、日期、项目简介中的西文和行内代码使用 Maple Mono。构建从 [assets/fonts/](./assets/fonts/) 加载字体。

## 构建与打包

构建工具依次查找 `TYPST` 环境变量指定的程序、项目里的 `.tools/bin/typst` 和系统路径中的 `typst`。都找不到时，通过 Cargo 在本地 `.tools/` 安装 Typst CLI 0.15 系列。首次下载和编译需要联网。示例使用 Typst 0.15.1 验证。

| 命令 | 用途 |
| --- | --- |
| `cargo xtask build` | 生成公开示例 `template.pdf` |
| `cargo xtask png` | 更新 README 使用的 `assets/resume-preview.png` |
| `cargo xtask png personal/resume.typ` | 将个人简历第一页导出为 192 DPI 的 `personal/resume.png` |
| `cargo xtask tools` | 查看实际使用的 Typst 版本 |
| `cargo xtask test` | 验证副本保护、输出路径、示例单页和长内容分页，比对本地与依赖方式生成的 PDF |
| `cargo xtask check` | 检查 Rust 格式、运行 Clippy 和上述测试，保留现有 PDF 和预览图 |
| `cargo xtask package` | 更新公开 PDF 和预览图，生成 `target/dist/resume-template-typst.zip` |
| `cargo xtask release` | 通过全部检查后打包，仅生成本地文件 |

[任务入口](./xtask/src/main.rs) 调度 [个人副本初始化](./xtask/src/personal.rs) 和 [Typst 编译](./xtask/src/typst.rs)。ZIP 只收录[打包清单](./crates/bundle/src/main.rs)里的文件。分享前请检查公开示例、PDF 和预览图。

已有 Typst 时，也可以在仓库根目录直接编译

```sh
typst compile --root . --font-path assets/fonts --ignore-system-fonts template.typ
```

编译个人副本时，把最后的文件名换成 `personal/resume.typ`。保留 `--root .`，让 Typst 从项目根目录加载共享主题和图片。

## 在独立仓库中复用模板

如果简历内容放在另一个仓库，可以通过 Cargo 直接依赖本项目。主题和字体只需在这里维护，个人资料与照片留在自己的仓库。

在使用方的 `xtask/Cargo.toml` 声明依赖。如果已有工作区依赖表，也可在根目录声明，再由 `xtask` 继承。

```toml
[dependencies]
resume-template = { git = "https://github.com/MCB-SMART-BOY/resume-template.git", branch = "main" }
```

当 `xtask/` 位于简历仓库根目录时，最小的编译入口如下。

```rust
use resume_template::Project;

fn main() -> std::io::Result<()> {
    let project = Project::from_xtask(env!("CARGO_MANIFEST_DIR"));
    let mut cmd = project.compiler("compile")?;
    project.run(cmd.args(["resume.typ", "resume.pdf"]))
}
```

在使用方的 `resume.typ` 中从同一包导入所需组件。各栏目也可以使用相同的导入语句。

```typst
#import sys.inputs.at("resume-template"): resume, section, entry

#show: resume.with(name: "八爪猫", one-page: true)

#section("教育背景", "EDUCATION")[
  #entry(title: [八爪科技大学 · 软件工程本科])[
    - 参与海洋观测站的数据采集平台开发。
  ]
]
```

有照片时，在使用方的资料文件中写 `avatar: read("/assets/photo.jpg", encoding: none),`。Typst 包内的文件路径相对于包根目录解析，因此照片由简历项目读取后传给模板。

[构建脚本](./build.rs) 将入口与四个主题文件放进 Cargo 构建目录下的本地 Typst 包。[Rust 库](./src/lib.rs) 设置包路径、字体和导入名，无需全局安装模板。首次运行 `cargo run -p xtask` 后提交使用方的 `Cargo.lock`，后续使用 `--locked` 构建。需要跟进模板更新时运行 `cargo update -p resume-template`，检查生成的 PDF 后再提交锁文件。

### 已有 Typst 简历

已有单文件 Typst 简历可以继续用 `cargo xtask build personal.typ` 构建。[resume.typ](./resume.typ) 保留原导入接口，包括 `entry` 的位置参数和 `tags`、`project`、`tech`、`brief`。迁移到按栏目分文件的结构时，先初始化个人副本，再把旧内容移入对应文件。
