use std::{
    collections::BTreeSet,
    fs::{self, File},
    io::{self, Write},
    path::Path,
};
use zip::{ZipWriter, write::SimpleFileOptions};

// 只收录公开示例和重建它所需的文件。不要遍历整个工作区。
pub const FILES: &str = include_str!("../files.txt");
pub const MANIFEST: &str = "crates/bundle/files.txt";
pub const PREVIEW: &str = "assets/resume-preview.png";

/// 公开包与更新共用一份清单。上游提供的路径也必须在本地允许的范围内。
pub fn sources(list: &str) -> io::Result<BTreeSet<&str>> {
    let mut files = BTreeSet::new();
    for file in list.lines() {
        let allowed = match file.split_once('/') {
            Some((dir, _)) => {
                matches!(
                    dir,
                    "assets" | "crates" | "example" | "src" | "tests" | "theme" | "xtask"
                ) || file == ".cargo/config.toml"
            }
            None => matches!(
                file,
                ".gitignore"
                    | ".gitattributes"
                    | "README.md"
                    | "Cargo.toml"
                    | "Cargo.lock"
                    | "rust-toolchain.toml"
                    | "build.rs"
                    | "resume.typ"
                    | "template.typ"
            ),
        };
        let valid = file.split('/').all(|part| {
            !part.is_empty()
                && !part.ends_with('.')
                && !part.eq_ignore_ascii_case(".git")
                && part
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
        });
        if !allowed || !valid || file == PREVIEW || !files.insert(file) {
            return Err(io::Error::other(format!("无效或重复的模板路径 {file:?}")));
        }
    }
    if !files.contains(MANIFEST) {
        return Err(io::Error::other("模板清单不完整"));
    }
    Ok(files)
}

/// 逐层检查，避免通过链接把个人资料读进公开包或写入个人目录。
pub fn regular_file(root: &Path, file: &str) -> io::Result<bool> {
    let mut path = root.to_owned();
    for part in file.split('/') {
        path.push(part);
        match fs::symlink_metadata(&path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(false),
            Err(e) => return Err(e),
            Ok(m) if m.is_symlink() => {
                return Err(io::Error::other(format!(
                    "模板路径含有符号链接 {}",
                    path.display()
                )));
            }
            Ok(_) => {}
        }
    }
    if !path.is_file() {
        return Err(io::Error::other(format!("模板路径不是普通文件 {file}")));
    }
    Ok(true)
}

/// 两份预览只接收本次从 example/ 编译的字节，不读取工作区中的成品。
pub fn package(root: &Path, pdf: &[u8], png: &[u8]) -> io::Result<()> {
    let dist = root.join("target/dist");
    fs::create_dir_all(&dist)?;
    let name = "resume-template-typst.zip";
    let temp = dist.join("resume-template-typst.zip.tmp");
    let mut zip = ZipWriter::new(File::create(&temp)?);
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
    for (file, data) in [("template.pdf", pdf), (PREVIEW, png)] {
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
fn only_portable_source_files_are_packaged() -> io::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for file in sources(FILES)? {
        assert!(!file.ends_with(".pdf") && !file.ends_with(".png"));
        assert!(regular_file(&root, file)?, "{file}");
    }
    Ok(())
}

#[test]
fn private_or_ambiguous_paths_are_never_allowed() {
    for file in [
        "personal/profile.typ",
        "personal/photo.jpg",
        "resume.pdf",
        "template.pdf",
        "../profile.typ",
        "theme/../personal/profile.typ",
        "/theme/a.typ",
        ".git/config",
        "assets/.git/hooks/commit",
        "theme/**",
        "theme\\bad",
        PREVIEW,
        MANIFEST,
    ] {
        assert!(sources(&format!("{MANIFEST}\n{file}")).is_err(), "{file}");
    }
}

#[cfg(unix)]
#[test]
fn refuses_symlinked_source_directories() -> io::Result<()> {
    let root = std::env::temp_dir().join(format!("resume-bundle-test-{}", std::process::id()));
    fs::create_dir(&root)?;
    std::os::unix::fs::symlink("personal", root.join("theme"))?;
    assert!(regular_file(&root, "theme/styles.typ").is_err());
    fs::remove_dir_all(root)
}
