mod personal;
mod typst;

use resume_template::Project;
use std::{env, io, process::Command};
use typst::Document;

const HELP: &str = "cargo xtask init                         初始化 personal/，已有目录保持原样
cargo xtask [build|watch|png] [文件.typ]   默认使用 personal/，没有个人资料时使用 example/
cargo xtask check | test | release       检查、测试或发布当前简历
cargo xtask package                      仅打包公开模板和示例
cargo xtask tools                        显示 Typst 版本";

fn project() -> Project<'static> {
    Project::from_xtask(env!("CARGO_MANIFEST_DIR"))
}

fn main() -> io::Result<()> {
    let mut args = env::args().skip(1);
    let task = args.next().unwrap_or_else(|| "build".into());
    let input = args.next();
    if args.next().is_some() {
        return Err(io::Error::other(HELP));
    }
    match task.as_str() {
        "build" | "watch" | "png" => Document::select(input.as_deref())?.render(&task),
        _ if input.is_some() => Err(io::Error::other(HELP)),
        "tools" => project().run(Command::new(project().executable()?).arg("--version")),
        "init" => personal::init(),
        "check" => {
            let current = Document::select(None)?;
            project().check()?;
            current.checked_pdf().map(|_| ())
        }
        "test" => project().test(),
        "package" => typst::package(),
        "release" => typst::release(),
        "help" | "--help" | "-h" => {
            println!("{HELP}");
            Ok(())
        }
        _ => Err(io::Error::other(HELP)),
    }
}
