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

[![中文简历整页预览（虚构示例）](./assets/resume-preview.png)](./template.pdf)

安装 Rust stable，在项目根目录运行

```sh
cargo xtask init
cargo xtask watch
```

填写 `personal/` 中的资料，打开 `resume.pdf` 预览。运行 `cargo xtask help` 查看命令。

[使用说明与模板更新](https://github.com/MCB-SMART-BOY/resume-template#readme)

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
