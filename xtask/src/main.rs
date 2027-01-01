mod compiler;
mod document;
mod personal;
mod release;
mod update;

use document::{Document, Format};
use std::{
    env, io,
    path::Path,
    process::{Command, ExitCode},
};

const HELP: &str = "cargo xtask init                        初始化个人资料，保留已有目录
cargo xtask update [--check]            同步公开模板，--check 只查看变更
cargo xtask [build|watch|png] [文件.typ]  默认编译 personal/，没有个人资料时使用 example/
cargo xtask check | test | release      检查、测试或导出当前简历
cargo xtask package                     仅打包公开模板和示例
cargo xtask tools                       显示 Typst 版本";

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask 位于工作区根目录下")
}

fn run(cmd: &mut Command) -> io::Result<()> {
    let status = cmd.current_dir(root()).status()?;
    if !status.success() {
        return Err(io::Error::other(format!("{cmd:?} 退出，{status}")));
    }
    Ok(())
}

fn test() -> io::Result<()> {
    run(Command::new(env!("CARGO"))
        .args(["test", "--locked", "--workspace"])
        .env("TYPST", compiler::executable()?))
}

fn check() -> io::Result<()> {
    run(Command::new(env!("CARGO")).args(["fmt", "--all", "--", "--check"]))?;
    run(Command::new(env!("CARGO")).args([
        "clippy",
        "--locked",
        "--workspace",
        "--all-targets",
        "--",
        "-D",
        "warnings",
    ]))?;
    test()
}

fn main() -> ExitCode {
    if let Err(error) = dispatch() {
        eprintln!("{error}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn dispatch() -> io::Result<()> {
    let mut args = env::args().skip(1);
    let task = args.next().unwrap_or_else(|| "build".into());
    let input = args.next();
    if args.next().is_some() {
        return Err(io::Error::other(HELP));
    }
    match (task.as_str(), input.as_deref()) {
        ("build", file) => Document::select(file)?.render(Format::Pdf, false),
        ("watch", file) => Document::select(file)?.render(Format::Pdf, true),
        ("png", file) => Document::select(file)?.render(Format::Png, false),
        ("update", None | Some("--check")) => update::run(input.is_some()),
        ("init", None) => personal::init(),
        ("check", None) => {
            let document = Document::select(None)?;
            check()?;
            document.compile(Format::Pdf).map(|_| ())
        }
        ("test", None) => test(),
        ("package", None) => release::publish(Document::Example),
        ("release", None) => {
            let document = Document::select(None)?;
            check()?;
            release::publish(document)
        }
        ("tools", None) => run(Command::new(compiler::executable()?).arg("--version")),
        ("help" | "--help" | "-h", None) => {
            println!("{HELP}");
            Ok(())
        }
        _ => Err(io::Error::other(HELP)),
    }
}
