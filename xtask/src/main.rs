mod personal;
mod typst;

use resume_template::Project;
use std::{env, io, path::Path, process::Command};

const HELP: &str = "cargo xtask [build|watch|png] [文件.typ]
cargo xtask init | check | test | package | release | tools";

fn project() -> Project<'static> {
    Project::from_xtask(env!("CARGO_MANIFEST_DIR"))
}

fn package() -> io::Result<()> {
    let example = Path::new(typst::EXAMPLE);
    typst::render("build", example)?;
    typst::render("png", example)?;
    project().cargo(&["run", "--locked", "--quiet", "-p", "resume-bundle"])
}

fn main() -> io::Result<()> {
    let mut args = env::args().skip(1);
    let task = args.next().unwrap_or_else(|| "build".into());
    let input = args.next();
    if args.next().is_some() {
        return Err(io::Error::other(HELP));
    }
    match task.as_str() {
        "build" | "watch" | "png" => {
            let path = input.as_deref().unwrap_or(typst::EXAMPLE);
            typst::render(&task, Path::new(path))
        }
        _ if input.is_some() => Err(io::Error::other(HELP)),
        "tools" => project().run(Command::new(project().executable()?).arg("--version")),
        "init" => personal::init(),
        "check" => project().check(),
        "test" => project().test(),
        "package" => package(),
        "release" => {
            project().check()?;
            package()
        }
        "help" | "--help" | "-h" => {
            println!("{HELP}");
            Ok(())
        }
        _ => Err(io::Error::other(HELP)),
    }
}
