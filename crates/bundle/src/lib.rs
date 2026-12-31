use std::{
    fs::{self, File},
    io::{self, Write},
    path::Path,
};
use zip::{ZipWriter, write::SimpleFileOptions};

// 只收录公开示例和重建它所需的文件。不要遍历整个工作区。
const FILES: &[&str] = &[
    "README.md",
    "template.typ",
    "resume.typ",
    "example/profile.typ",
    "example/education.typ",
    "example/skills.typ",
    "example/projects.typ",
    "example/awards.typ",
    "theme/styles.typ",
    "theme/components.typ",
    "theme/header.typ",
    "theme/document.typ",
    "assets/avatar-example.svg",
    "assets/fonts/SourceHanSerifSC-Regular.otf",
    "assets/fonts/OFL-SourceHanSerif.txt",
    "assets/fonts/SourceHanSansCN-Regular.ttf",
    "assets/fonts/SourceHanSansCN-Bold.ttf",
    "assets/fonts/JetBrainsMono-Regular.ttf",
    "assets/fonts/JetBrainsMono-Bold.ttf",
    "assets/fonts/OFL-JetBrainsMono.txt",
    "assets/fonts/MapleMono-NF-CN-Regular.ttf",
    "assets/fonts/iconfont.ttf",
    "Cargo.toml",
    "Cargo.lock",
    "build.rs",
    "src/lib.rs",
    "rust-toolchain.toml",
    ".cargo/config.toml",
    ".gitignore",
    ".gitattributes",
    "xtask/Cargo.toml",
    "xtask/src/main.rs",
    "xtask/src/personal.rs",
    "xtask/src/typst.rs",
    "tests/layout.typ",
    "crates/bundle/Cargo.toml",
    "crates/bundle/src/lib.rs",
];

/// 两份预览只接收本次从 example/ 编译的字节，不读取工作区中的成品。
pub fn package(root: &Path, pdf: &[u8], png: &[u8]) -> io::Result<()> {
    let dist = root.join("target/dist");
    fs::create_dir_all(&dist)?;
    let name = "resume-template-typst.zip";
    let temp = dist.join("resume-template-typst.zip.tmp");
    let mut zip = ZipWriter::new(File::create(&temp)?);
    for file in FILES {
        let mut input = File::open(root.join(file))?;
        zip.start_file(
            format!("resume-template/{file}"),
            SimpleFileOptions::default(),
        )?;
        io::copy(&mut input, &mut zip)?;
    }
    for (file, data) in [("template.pdf", pdf), ("assets/resume-preview.png", png)] {
        zip.start_file(
            format!("resume-template/{file}"),
            SimpleFileOptions::default(),
        )?;
        zip.write_all(data)?;
    }
    zip.finish()?.sync_all()?;
    fs::rename(temp, dist.join(name))?;
    println!("target/dist/{name}");
    Ok(())
}

#[test]
fn only_portable_source_files_are_packaged() {
    let mut seen = std::collections::HashSet::new();
    for file in FILES {
        assert!(seen.insert(file), "重复的打包路径 {file}");
        assert!(!file.starts_with("personal/"));
        assert!(!file.ends_with(".pdf") && !file.ends_with(".png"));
        assert!(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .join(file)
                .is_file(),
            "{file}"
        );
    }
}
