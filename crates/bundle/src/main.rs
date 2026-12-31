use std::{
    fs::{self, File},
    io,
    path::Path,
};
use zip::{ZipWriter, write::SimpleFileOptions};

// 只收录公开示例和重建它所需的文件。不要遍历整个工作区。
const FILES: &[&str] = &[
    "README.md",
    "template.typ",
    "resume.typ",
    "template.pdf",
    "content/profile.typ",
    "content/education.typ",
    "content/skills.typ",
    "content/projects.typ",
    "content/awards.typ",
    "theme/styles.typ",
    "theme/components.typ",
    "theme/header.typ",
    "theme/document.typ",
    "assets/resume-preview.png",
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
    "rust-toolchain.toml",
    ".cargo/config.toml",
    ".vscode/settings.json",
    ".gitignore",
    ".gitattributes",
    "Makefile",
    "xtask/Cargo.toml",
    "xtask/src/main.rs",
    "xtask/src/personal.rs",
    "xtask/src/typst.rs",
    "tests/layout.typ",
    "crates/bundle/Cargo.toml",
    "crates/bundle/src/main.rs",
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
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
    zip.finish()?.sync_all()?;
    fs::rename(temp, dist.join(name))?;
    println!("target/dist/{name}");
    Ok(())
}
