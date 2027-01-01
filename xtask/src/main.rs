mod compiler;
mod doctor;
mod document;
mod help;
mod personal;
mod release;
mod review;
mod staged;
mod update;

use document::{Document, Format};
use std::{
    env, io,
    path::Path,
    process::{Command, ExitCode},
};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask 位于工作区根目录下")
}

fn run(cmd: &mut Command) -> io::Result<()> {
    let program = cmd.get_program().to_string_lossy().into_owned();
    let status = cmd.current_dir(root()).status().map_err(|err| {
        io::Error::new(
            err.kind(),
            format!("无法运行 {program}，请用 cargo xtask doctor 检查环境。{err}"),
        )
    })?;
    if !status.success() {
        return Err(io::Error::other(format!(
            "{program} 未正常完成（{status}）"
        )));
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
        return Err(help::invalid(&task));
    }
    match (task.as_str(), input.as_deref()) {
        ("help" | "--help" | "-h", name) => help::show(name),
        (name, Some("-h" | "--help")) => help::show(Some(name)),
        ("doctor", None) => doctor::run(),
        ("review", None) => review::run(),
        ("agents", None | Some("--check")) => update::agents::run(input.is_some()),
        ("update", None | Some("--check")) => update::run(input.is_some()),
        ("init", None | Some("--full")) => personal::init(input.is_some()),
        (name, Some(arg)) if arg.starts_with('-') => Err(help::invalid(name)),
        ("build", file) => Document::select(file)?.render(Format::Pdf, false),
        ("watch", file) => Document::select(file)?.render(Format::Pdf, true),
        ("png", file) => Document::select(file)?.render(Format::Png, false),
        ("check", None) => {
            let document = Document::select(None)?;
            check()?;
            document.compile(Format::Pdf).map(|_| ())
        }
        ("test", None) => test(),
        ("package", None) => release::publish(Document::Example),
        ("release", None) => {
            let document = Document::select(None)?;
            if document == Document::Example {
                check()?;
            }
            release::publish(document)
        }
        ("tools", None) => run(Command::new(compiler::executable()?).arg("--version")),
        _ => Err(help::invalid(&task)),
    }
}
