//! 更新和打包共用的源码边界。清单只描述允许复制的文件。
use std::{collections::BTreeSet, fs, io, path::Path};

pub const FILES: &str = include_str!("../files.txt");
pub const MANIFEST: &str = "crates/bundle/files.txt";
pub const PREVIEW: &str = "assets/resume-preview.png";
pub const README: &str = "README.md";

/// 公开包与更新共用一份清单。上游提供的路径也必须在本地允许的范围内。
pub fn sources(list: &str) -> io::Result<BTreeSet<&str>> {
    let mut files = BTreeSet::new();
    for file in list.lines() {
        let allowed = match file.split_once('/') {
            Some((dir, _)) => {
                matches!(
                    dir,
                    "assets" | "crates" | "example" | "tests" | "theme" | "xtask"
                ) || file == ".cargo/config.toml"
            }
            None => matches!(
                file,
                ".gitignore"
                    | ".gitattributes"
                    | README
                    | "Cargo.toml"
                    | "Cargo.lock"
                    | "rust-toolchain.toml"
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
    // 清单保留旧客户端识别的首页路径，但两个仓库的 README 始终独立。
    files.remove(README);
    Ok(files)
}

/// 新建资料时只复制清单明确列出的示例，避免重复维护文件名。
pub fn examples() -> io::Result<Vec<&'static str>> {
    let names: Vec<_> = sources(FILES)?
        .into_iter()
        .filter_map(|path| path.strip_prefix("example/"))
        .filter(|name| name.ends_with(".typ") && !name.contains('/'))
        .collect();
    if !names.contains(&"profile.typ") {
        return Err(io::Error::other("模板清单缺少 example/profile.typ"));
    }
    Ok(names)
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

#[test]
fn private_or_ambiguous_paths_are_never_allowed() {
    for file in [
        "personal/profile.typ",
        "personal/photo.jpg",
        "AGENTS.md",
        ".agents/skills/resume-test/SKILL.md",
        ".github/workflows/ci.yml",
        "resume.png",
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

#[test]
fn tracked_modules_have_a_manifest_entry() -> io::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    if !root.join(".git").try_exists()? {
        // 从 ZIP 解压的用户没有 Git 索引。
        return Ok(());
    }
    let tracked = std::process::Command::new("git")
        .current_dir(&root)
        .args([
            "ls-files", "-z", "--", "theme/", "example/", "tests/", "xtask/", "crates/",
        ])
        .output()?;
    assert!(tracked.status.success(), "无法核对 Git 文件列表");
    let files = sources(FILES)?;
    let paths = String::from_utf8(tracked.stdout).map_err(io::Error::other)?;
    for file in paths.split_terminator('\0') {
        // update 只改工作区。迁移时 Git 索引中仍可能记录已移除的旧模块。
        if !root.join(file).is_file() {
            continue;
        }
        if file.ends_with(".typ") || file.ends_with(".rs") || file.ends_with("Cargo.toml") {
            assert!(files.contains(file), "请把 {file} 登记到 {MANIFEST}");
        }
    }
    Ok(())
}
