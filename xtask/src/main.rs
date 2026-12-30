use std::{
    env, io,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

const HELP: &str = "cargo xtask [build|watch|png] [文件.typ]
cargo xtask check | test | package | release | tools";

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn run(command: &mut Command) -> io::Result<()> {
    let status = command.current_dir(root()).status()?;
    if !status.success() {
        return Err(io::Error::other(format!("{command:?} 退出，{status}")));
    }
    Ok(())
}

fn cargo(args: &[&str]) -> io::Result<()> {
    run(Command::new(env!("CARGO")).args(args))
}

// 优先使用指定路径和本项目的编译器。首次安装只写到本项目，不改全局工具链。
fn typst() -> io::Result<PathBuf> {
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
    cmd.arg(action).args([
        "--root",
        ".",
        "--font-path",
        "assets/fonts",
        "--ignore-system-fonts",
    ]);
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

fn build(action: &str, file: &Path) -> io::Result<()> {
    let input = source(file)?;
    let output = input.with_extension(if action == "png" { "png" } else { "pdf" });
    let mut cmd = compiler(
        &typst()?,
        if action == "watch" {
            "watch"
        } else {
            "compile"
        },
    );
    if action == "png" {
        cmd.args(["--ppi", "192", "--pages", "1"]);
    }
    if let Ok(title) = env::var("TITLE") {
        cmd.arg("--input").arg(format!("title={title}"));
    }
    run(cmd.arg("--").arg(input).arg(&output))?;
    println!("{}", output.display());
    Ok(())
}

fn check() -> io::Result<()> {
    cargo(&["fmt", "--all", "--", "--check"])?;
    cargo(&[
        "clippy",
        "--locked",
        "--workspace",
        "--all-targets",
        "--",
        "-D",
        "warnings",
    ])?;
    run(compiler(&typst()?, "compile")
        .args(["--format", "pdf", "template.typ", "-"])
        .stdout(Stdio::null()))
}

fn test() -> io::Result<()> {
    let bin = typst()?;
    run(Command::new(env!("CARGO"))
        .args(["test", "--locked", "--workspace"])
        .env("TYPST", bin))
}

fn main() -> io::Result<()> {
    let mut args = env::args().skip(1);
    let task = args.next().unwrap_or_else(|| "build".into());
    let input = args.next();
    if args.next().is_some()
        || (input.is_some() && !matches!(task.as_str(), "build" | "watch" | "png"))
    {
        return Err(io::Error::other(HELP));
    }
    match task.as_str() {
        "build" | "watch" | "png" => {
            build(&task, Path::new(input.as_deref().unwrap_or("template.typ")))
        }
        "tools" => run(Command::new(typst()?).arg("--version")),
        "check" => check(),
        "test" => test(),
        "package" | "release" => {
            if task == "release" {
                check()?;
                test()?;
            }
            build("build", Path::new("template.typ"))?;
            cargo(&["run", "--locked", "--quiet", "-p", "resume-bundle"])
        }
        "help" | "--help" | "-h" => {
            println!("{HELP}");
            Ok(())
        }
        _ => Err(io::Error::other(HELP)),
    }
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

    fn render(input: &str, format: &str) {
        let result = compiler(&typst().unwrap(), "compile")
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
        render("template.typ", "png");
    }

    #[test]
    fn wrapped_and_paginated_content() {
        render("tests/layout.typ", "pdf");
    }
}
