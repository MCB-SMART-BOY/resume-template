use super::*;
use crate::compiler;
use resume_bundle::manifest::{FILES, sources};
use std::path::PathBuf;

// 用真实入口和主题试排。临时目录内只有公开的 Typst 源码，不复制用户资料。
struct Sample(PathBuf);

impl Sample {
    fn create(name: &str) -> io::Result<Self> {
        let dir = std::env::temp_dir().join(format!("resume-{name}-{}", std::process::id()));
        fs::create_dir(&dir)?;
        let sample = Self(dir);
        for path in sources(FILES)?.into_iter().filter(|p| p.ends_with(".typ")) {
            let target = sample.0.join(path);
            fs::create_dir_all(target.parent().unwrap())?;
            fs::copy(root().join(path), target)?;
        }
        Ok(sample)
    }

    fn compile(&self) -> io::Result<()> {
        let result = compiler::command("compile")?
            .current_dir(&self.0)
            .arg("--font-path")
            .arg(root().join("assets/fonts"))
            .args([
                "--input",
                "personal=true",
                "--format",
                "pdf",
                "template.typ",
                "-",
            ])
            .output()?;
        assert!(
            result.status.success()
                && result.stderr.is_empty()
                && result.stdout.starts_with(b"%PDF-"),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        Ok(())
    }
}

impl Drop for Sample {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn malformed_markers_never_silently_cut_off_content() {
    for markers in [
        "// region full\ncontent",
        "// endregion full",
        "// region full\n// region full",
    ] {
        assert!(starter(markers).is_err());
    }
}

#[test]
fn starter_leaves_room_for_an_extra_contribution() -> io::Result<()> {
    let sample = Sample::create("starter")?;
    assert!(!present(&sample.0)?);
    initialize(&sample.0, false)?;
    assert!(present(&sample.0)?);
    let dir = sample.0.join("personal");
    let projects = fs::read_to_string(dir.join("projects.typ"))?;
    assert_eq!(projects.matches("#entry(").count(), 3);
    assert!(!projects.contains("region full"));
    sample.compile()?;
    let (before, after) = projects
        .split_once("    / ")
        .expect("示例中应包含贡献短标题");
    fs::write(
        dir.join("projects.typ"),
        format!("{before}    / 数据分析: 按月整理运行日志并汇总主要变化。\n    / {after}"),
    )?;
    sample.compile()
}

#[test]
fn full_init_preserves_edits_and_rejects_partial_profiles() -> io::Result<()> {
    let sample = Sample::create("full")?;
    initialize(&sample.0, true)?;
    sample.compile()?;
    for name in examples()? {
        assert_eq!(
            fs::read(sample.0.join("personal").join(name))?,
            fs::read(root().join("example").join(name))?
        );
    }
    let profile = sample.0.join("personal/profile.typ");
    fs::write(&profile, "edited")?;
    for full in [false, true] {
        assert_eq!(
            initialize(&sample.0, full).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        assert_eq!(fs::read_to_string(&profile)?, "edited");
    }
    fs::remove_file(profile)?;
    assert!(
        present(&sample.0)
            .unwrap_err()
            .to_string()
            .contains("personal/profile.typ")
    );
    Ok(())
}

#[test]
fn public_readme_examples_replace_entire_files() -> io::Result<()> {
    // 私人首页独立维护，发布 ZIP 内为不含代码示例的快速上手说明。
    if root().join("personal").try_exists()? || !root().join("README.md").is_file() {
        return Ok(());
    }
    let readme = fs::read_to_string(root().join("README.md"))?.replace("\r\n", "\n");
    if !readme.contains("## 填写简历") {
        return Ok(());
    }
    let snippets: Vec<_> = readme
        .split("```typst\n")
        .skip(1)
        .map(|block| block.split_once("\n```").expect("Typst 示例缺少结束标记").0)
        .collect();
    assert_eq!(
        snippets.len(),
        2,
        "个人信息和项目应各有一段可复制的完整示例"
    );
    let sample = Sample::create("readme")?;
    initialize(&sample.0, false)?;
    for (name, code) in ["profile.typ", "projects.typ"].into_iter().zip(snippets) {
        fs::write(sample.0.join("personal").join(name), code)?;
        sample.compile()?;
    }
    Ok(())
}
