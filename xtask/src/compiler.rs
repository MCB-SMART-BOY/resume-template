use crate::{root, run};
use std::{env, io, path::PathBuf, process::Command};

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
    run(Command::new(env!("CARGO")).args([
        "install",
        "--locked",
        "--root",
        ".tools",
        "--version",
        "~0.15",
        "typst-cli",
    ]))?;
    Ok(local)
}

/// 所有构建与测试使用同一个源码根目录和随仓库分发的字体。
pub fn command(action: &str) -> io::Result<Command> {
    let mut cmd = Command::new(executable()?);
    cmd.current_dir(root()).args([
        action,
        "--root",
        ".",
        "--ignore-system-fonts",
        "--font-path",
        "assets/fonts",
    ]);
    Ok(cmd)
}
