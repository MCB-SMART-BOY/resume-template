pub mod agents;
pub mod manifest;

use manifest::{FILES, PREVIEW, README, regular_file, sources};
use std::{
    fs::File,
    io::{self, Seek, Write},
    path::Path,
};
use zip::{ZipWriter, write::SimpleFileOptions};

// 更新器只管理模板资源。使用随模板分发的副本，避免读取个人仓库自己的 LICENSE。
const TEMPLATE_LICENSE: &[u8] = include_bytes!("../../../assets/LICENSE-MIT.txt");

// 离线包使用固定的公开入口，绝不读取个人仓库的首页。
const PACKAGE_README: &str = r#"# Typst 中文简历

编辑 `personal/` 中的五份资料，保存后实时更新 PDF。字体和图标已随包提供。

[![中文简历整页预览（虚构示例）](./assets/resume-preview.png)](./template.pdf)

## 开始使用

用 [rustup](https://rustup.rs/) 安装 Rust stable，重新打开终端，在包含 `Cargo.toml` 的目录运行

```sh
cargo xtask init
cargo xtask watch
```

默认创建精简起稿。希望复制全部示例可在第一次运行时改用 `cargo xtask init --full`。已有 `personal/` 时直接运行 `cargo xtask watch`。

首次运行需要联网下载依赖。找不到 Typst 时会通过 Cargo 安装，也可提前安装 [Typst CLI](https://github.com/typst/typst/releases) 0.15.x。

## 用智能体协助

在支持项目指令的工具中打开本目录，直接说“请读 AGENTS.md，根据这些材料写一页简历。缺失的事实留给我确认”。[项目入口](./AGENTS.md)提供取舍、目标和验证三项技能。无需全局安装。只想自己填写可跳过。

## 填写与导出

打开 `resume.pdf`，把 `personal/profile.typ` 里的「八爪猫」改成你的姓名。参照 [example/](./example/) 逐项替换虚构内容。证件照可放在 `personal/photo.jpg`，添加或移除后请重启监听。

按 `Ctrl+C` 停止。用 `cargo xtask review` 查找残留示例并试排。运行 `cargo xtask release` 生成个人 PDF 和首页预览。遇到问题可运行 `cargo xtask doctor` 检查环境和排版。

个人资料和成品默认由 Git 忽略，请另行备份。安装 Git 后运行 `cargo xtask update --check` 查看可用更新，`cargo xtask update` 仅同步模板。需要更新技能时另运行 `cargo xtask agents`，发现自定义文件时会停止。

[填写示例、版式设置与常见问题](https://github.com/MCB-SMART-BOY/resume-template#readme)

模板原创部分采用 [MIT](./LICENSE)。[字体、图标与原作说明](./assets/NOTICE.txt) 随包提供。
"#;

/// 两份预览只接收本次从 example/ 编译的字节，不读取工作区中的成品。
pub fn write_zip(root: &Path, dest: impl Write + Seek, pdf: &[u8], png: &[u8]) -> io::Result<()> {
    let mut zip = ZipWriter::new(dest);
    for file in sources(FILES)? {
        if !regular_file(root, file)? {
            return Err(io::Error::other(format!("缺少打包文件 {file}")));
        }
        let mut input = File::open(root.join(file))?;
        zip.start_file(
            format!("resume-template/{file}"),
            SimpleFileOptions::default(),
        )?;
        io::copy(&mut input, &mut zip)?;
    }
    // 独立核验入口和技能。即使在个人仓库打包，也不会收录自定义指令。
    for (file, data) in agents::verified(root)? {
        zip.start_file(
            format!("resume-template/{file}"),
            SimpleFileOptions::default(),
        )?;
        zip.write_all(&data)?;
    }
    for (file, data) in [
        (README, PACKAGE_README.as_bytes()),
        ("LICENSE", TEMPLATE_LICENSE),
        ("template.pdf", pdf),
        (PREVIEW, png),
    ] {
        zip.start_file(
            format!("resume-template/{file}"),
            SimpleFileOptions::default(),
        )?;
        zip.write_all(data)?;
    }
    zip.finish()?;
    Ok(())
}

#[test]
fn package_preserves_licenses_without_reading_personal_terms() -> io::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let files = sources(FILES)?;
    assert!(!files.contains("LICENSE"));
    if !root.join("personal").try_exists()? && root.join("LICENSE").try_exists()? {
        assert_eq!(std::fs::read(root.join("LICENSE"))?, TEMPLATE_LICENSE);
    }
    for notice in [
        "assets/LICENSE-MIT.txt",
        "assets/NOTICE.txt",
        "assets/fonts/OFL-JetBrainsMono.txt",
        "assets/fonts/OFL-MapleMono.txt",
        "assets/fonts/OFL-SourceHanSans.txt",
        "assets/fonts/OFL-SourceHanSerif.txt",
        "assets/fonts/MIT-LapisCV.txt",
    ] {
        assert!(files.contains(notice), "打包清单缺少 {notice}");
    }
    Ok(())
}

#[test]
fn only_portable_source_files_are_packaged() -> io::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let files = sources(FILES)?;
    assert!(!files.contains(README));
    assert!(PACKAGE_README.contains(PREVIEW));
    assert!(!PACKAGE_README.contains("resume.png"));
    for file in files {
        assert!(!file.ends_with(".pdf") && !file.ends_with(".png"));
        assert!(regular_file(&root, file)?, "{file}");
    }
    Ok(())
}
