use crate::{cargo, root, run};
use std::{
    env, io,
    path::{Path, PathBuf},
    process::Command,
};

pub const EXAMPLE: &str = "template.typ";
const FONTS: &str = "assets/fonts";
const PREVIEW: &str = "assets/resume-preview.png";

// 优先使用指定路径和本项目的编译器。首次安装只写到本项目，不改全局工具链。
pub fn executable() -> io::Result<PathBuf> {
    if let Some(path) = env::var_os("TYPST").filter(|s| !s.is_empty()) {
        return Ok(path.into());
    }
    let local = root()
        .join(".tools/bin")
        .join(format!("typst{}", env::consts::EXE_SUFFIX));
    if local.is_file() {
        return Ok(local);
    }
    if Command::new("typst")
        .arg("--version")
        .output()
        .is_ok_and(|out| out.status.success())
    {
        return Ok("typst".into());
    }
    eprintln!("首次使用，正在通过 Cargo 将 Typst 安装到 .tools/ …");
    cargo(&[
        "install",
        "--locked",
        "--root",
        ".tools",
        "--version",
        "~0.15",
        "typst-cli",
    ])?;
    Ok(local)
}

fn compiler(bin: &Path, action: &str) -> Command {
    let mut cmd = Command::new(bin);
    cmd.arg(action)
        .args(["--root", ".", "--font-path", FONTS, "--ignore-system-fonts"]);
    cmd
}

fn source(name: &Path) -> io::Result<PathBuf> {
    let mut path = name.to_owned();
    if path.extension().is_none() {
        path.set_extension("typ");
    }
    if path.extension().is_none_or(|ext| ext != "typ") || !root().join(&path).is_file() {
        return Err(io::Error::other(format!(
            "找不到 Typst 源文件 {}",
            path.display()
        )));
    }
    Ok(path)
}

// 公开示例复用 README 的预览图，个人图片始终留在源文件旁。
fn preview(input: &Path) -> PathBuf {
    if root().join(input) == root().join(EXAMPLE) {
        PREVIEW.into()
    } else {
        input.with_extension("png")
    }
}

pub fn render(task: &str, file: &Path) -> io::Result<()> {
    let input = source(file)?;
    let action = if task == "watch" { "watch" } else { "compile" };
    let mut cmd = compiler(&executable()?, action);
    let output = if task == "png" {
        cmd.args(["--ppi", "192", "--pages", "1"]);
        preview(&input)
    } else {
        input.with_extension("pdf")
    };
    run(cmd.arg("--").arg(input).arg(&output))?;
    println!("{}", output.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_name_with_or_without_extension() {
        assert_eq!(
            source(Path::new("template")).unwrap(),
            source(Path::new("template.typ")).unwrap()
        );
        assert!(source(Path::new("template.pdf")).is_err());
    }

    #[test]
    fn only_the_public_example_updates_the_readme_preview() {
        assert_eq!(preview(Path::new("./template.typ")), Path::new(PREVIEW));
        assert_eq!(
            preview(Path::new("personal/template.typ")),
            Path::new("personal/template.png")
        );
    }

    fn assert_render(input: &str, format: &str) {
        let result = compiler(&executable().unwrap(), "compile")
            .current_dir(root())
            .args(["--format", format, input, "-"])
            .output()
            .unwrap();
        assert!(
            result.status.success() && result.stderr.is_empty(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(!result.stdout.is_empty());
    }

    #[test]
    fn example_is_one_page() {
        // Typst 只允许将单页 PNG 写入标准输出。
        assert_render(EXAMPLE, "png");
    }

    #[test]
    fn wrapped_and_paginated_content() {
        assert_render("tests/layout.typ", "pdf");
    }
}
