use super::git::run as git;
use super::*;
use resume_bundle::manifest::README;

pub(super) fn commit(dir: &Path) -> io::Result<()> {
    git(dir, &["add", "-f", "."])?;
    git(
        dir,
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "-c",
            "commit.gpgSign=false",
            "commit",
            "-qm",
            "test",
        ],
    )?;
    Ok(())
}

#[test]
fn update_checks_conflicts_and_only_changes_template_files() -> io::Result<()> {
    let tmp = env::temp_dir().join(format!("resume-sync-test-{}", std::process::id()));
    fs::create_dir(&tmp)?;
    let src = tmp.join("upstream");
    let dst = tmp.join("personal copy");
    let repo = tmp.join("fetch");
    let old = "crates/bundle/files.txt\ntheme/old.typ\nREADME.md\n";
    let new = old.replace("old.typ", "new.typ");
    for dir in [&src, &dst] {
        for folder in ["crates/bundle", "assets", "theme", "personal"] {
            fs::create_dir_all(dir.join(folder))?;
        }
        fs::write(dir.join(MANIFEST), old)?;
        fs::write(dir.join(PREVIEW), [0, 1])?;
        fs::write(dir.join("theme/old.typ"), "old")?;
        fs::write(dir.join(README), "v1")?;
    }
    git(&src, &["init", "-q", "-b", "main"])?;
    commit(&src)?;
    fs::write(src.join(MANIFEST), &new)?;
    fs::write(src.join(PREVIEW), [0, 2])?;
    fs::remove_file(src.join("theme/old.typ"))?;
    fs::write(src.join("theme/new.typ"), "new")?;
    fs::write(src.join(README), "v2")?;
    let homepage = "[![我的简历](./resume.png)](./resume.pdf)";
    fs::write(dst.join(README), homepage)?;
    let personal = [
        "personal/profile.typ",
        "personal/photo.jpg",
        "resume.png",
        "resume.pdf",
        "template.pdf",
        "theme/local.typ",
        "AGENTS.md",
    ];
    for path in personal {
        fs::write(src.join(path), "unlisted")?;
        fs::write(dst.join(path), "keep")?;
    }
    commit(&src)?;

    let update = |list: &str, check| {
        fs::create_dir(&repo)?;
        let result = sync(&dst, &repo, src.to_str().unwrap(), list, check);
        fs::remove_dir_all(&repo)?;
        result
    };
    update(old, true)?;
    assert!(!dst.join("theme/new.typ").exists());
    assert_eq!(fs::read_to_string(dst.join(README))?, homepage);
    fs::write(dst.join("theme/new.typ"), "local")?;
    assert!(update(old, false).is_err());
    assert_eq!(fs::read_to_string(dst.join("theme/new.typ"))?, "local");
    fs::remove_file(dst.join("theme/new.typ"))?;
    fs::write(dst.join("theme/old.typ"), "edited")?;
    assert!(update(old, false).is_err());
    assert_eq!(fs::read_to_string(dst.join(README))?, homepage);
    fs::write(dst.join("theme/old.typ"), "old")?;

    update(old, false)?;
    assert_eq!(fs::read_to_string(dst.join(MANIFEST))?, new);
    update(&new, false)?;
    assert!(!dst.join("theme/old.typ").exists());
    assert_eq!(fs::read_to_string(dst.join("theme/new.typ"))?, "new");
    assert_eq!(fs::read_to_string(dst.join(README))?, homepage);
    assert_eq!(fs::read(dst.join(PREVIEW))?, [0, 2]);
    for path in personal {
        assert_eq!(fs::read_to_string(dst.join(path))?, "keep");
    }
    fs::remove_dir_all(tmp)
}

// 同一份源码可以有不同编译器生成的预览图。保留本地版本，仍然同步源码。
#[test]
fn preview_is_independent_of_source_version() -> io::Result<()> {
    let tmp = env::temp_dir().join(format!("resume-preview-test-{}", std::process::id()));
    fs::create_dir(&tmp)?;
    let src = tmp.join("src");
    let dst = tmp.join("dst");
    let repo = tmp.join("fetch");
    let list = "crates/bundle/files.txt\ntemplate.typ\n";
    for dir in [&src, &dst] {
        fs::create_dir_all(dir.join("crates/bundle"))?;
        fs::create_dir_all(dir.join("assets"))?;
        fs::write(dir.join(MANIFEST), list)?;
        fs::write(dir.join("template.typ"), "v1")?;
        fs::write(dir.join(PREVIEW), "official-1")?;
    }
    git(&src, &["init", "-q", "-b", "main"])?;
    commit(&src)?;
    let update = || -> io::Result<()> {
        fs::create_dir(&repo)?;
        let outcome = sync(&dst, &repo, src.to_str().unwrap(), list, false);
        fs::remove_dir_all(&repo)?;
        outcome
    };
    fs::write(src.join(PREVIEW), "official-2")?;
    commit(&src)?;
    update()?;
    assert_eq!(fs::read(dst.join(PREVIEW))?, b"official-2");

    fs::write(dst.join(PREVIEW), "custom")?;
    fs::write(src.join("template.typ"), "v2")?;
    fs::write(src.join(PREVIEW), "official-3")?;
    commit(&src)?;
    update()?;
    update()?;
    assert_eq!(fs::read(dst.join("template.typ"))?, b"v2");
    assert_eq!(fs::read(dst.join(PREVIEW))?, b"custom");

    fs::remove_file(dst.join(PREVIEW))?;
    fs::write(src.join("template.typ"), "v3")?;
    commit(&src)?;
    update()?;
    assert_eq!(fs::read(dst.join("template.typ"))?, b"v3");
    assert!(!dst.join(PREVIEW).exists());
    fs::remove_dir_all(tmp)
}

// 旧版 ZIP 可能混用 LF 与 CRLF。仅行尾差异可以接受，二进制和实际编辑必须保留。
#[test]
fn windows_text_endings_do_not_mask_real_changes() -> io::Result<()> {
    let dir = env::temp_dir().join(format!("resume-eol-test-{}", std::process::id()));
    fs::create_dir(&dir)?;
    fs::write(dir.join("plain.typ"), b"abc\n")?;
    fs::write(dir.join("windows.typ"), b"abc\r\n")?;
    fs::write(dir.join("edit.typ"), b"abC\r\n")?;
    fs::write(dir.join("one.png"), b"\x89PNG\r\n\x1a\n\0")?;
    fs::write(dir.join("two.png"), b"\x89PNG\n\x1a\n\0")?;
    let paths = BTreeSet::from(["plain.typ", "windows.typ", "edit.typ", "one.png", "two.png"]);
    let ids = git::local_tree(&dir, &paths)?;
    assert_eq!(ids["plain.typ"], ids["windows.typ"]);
    assert_ne!(ids["plain.typ"], ids["edit.typ"]);
    assert_ne!(ids["one.png"], ids["two.png"]);
    assert_eq!(fs::read(dir.join("windows.typ"))?, b"abc\r\n");
    fs::remove_dir_all(dir)
}
