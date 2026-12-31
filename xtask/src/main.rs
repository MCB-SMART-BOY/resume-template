mod personal;
mod typst;

use std::{env, io, path::Path, process::Command};

const HELP: &str = "cargo xtask [build|watch|png] [文件.typ]
cargo xtask init | check | test | package | release | tools";

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask 必须位于工作区根目录下")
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

fn check_rust() -> io::Result<()> {
    cargo(&["fmt", "--all", "--", "--check"])?;
    cargo(&[
        "clippy",
        "--locked",
        "--workspace",
        "--all-targets",
        "--",
        "-D",
        "warnings",
    ])
}

fn test() -> io::Result<()> {
    run(Command::new(env!("CARGO"))
        .args(["test", "--locked", "--workspace"])
        .env("TYPST", typst::executable()?))
}

fn package() -> io::Result<()> {
    typst::render_example()?;
    cargo(&["run", "--locked", "--quiet", "-p", "resume-bundle"])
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
            let path = input.as_deref().unwrap_or(typst::EXAMPLE);
            typst::build(&task, Path::new(path))
        }
        "tools" => run(Command::new(typst::executable()?).arg("--version")),
        "init" => personal::init(),
        "check" => {
            check_rust()?;
            typst::check()
        }
        "test" => test(),
        "package" => package(),
        "release" => {
            check_rust()?;
            test()?;
            package()
        }
        "help" | "--help" | "-h" => {
            println!("{HELP}");
            Ok(())
        }
        _ => Err(io::Error::other(HELP)),
    }
}
