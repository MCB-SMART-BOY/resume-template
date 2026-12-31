use crate::{cargo, root, run};
use std::{
    env, io,
    path::{Path, PathBuf},
    process::{Command, Stdio},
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

fn render(
    bin: &Path,
    action: &str,
    input: &Path,
    output: &Path,
    title: Option<&str>,
) -> io::Result<()> {
    let mut cmd = compiler(
        bin,
        if action == "watch" {
            "watch"
        } else {
            "compile"
        },
    );
    if action == "png" {
        cmd.args(["--ppi", "192", "--pages", "1"]);
    }
    if let Some(title) = title {
        cmd.arg("--input").arg(format!("title={title}"));
    }
    run(cmd.arg("--").arg(input).arg(output))?;
    println!("{}", output.display());
    Ok(())
}

pub fn build(action: &str, file: &Path) -> io::Result<()> {
    let input = source(file)?;
    let output = input.with_extension(if action == "png" { "png" } else { "pdf" });
    let title = env::var("TITLE").ok();
    render(&executable()?, action, &input, &output, title.as_deref())
}

// 公开 ZIP 的 PDF 与 README 预览来自同一个入口，不继承个人文档标题。
pub fn render_example() -> io::Result<()> {
    let bin = executable()?;
    let input = Path::new(EXAMPLE);
    render(&bin, "build", input, &input.with_extension("pdf"), None)?;
    render(&bin, "png", input, Path::new(PREVIEW), None)
}

pub fn check() -> io::Result<()> {
    run(compiler(&executable()?, "compile")
        .args(["--format", "pdf", EXAMPLE, "-"])
        .stdout(Stdio::null()))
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
