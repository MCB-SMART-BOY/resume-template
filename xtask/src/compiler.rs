use crate::{root, run};
use std::{
    env, io,
    path::{Path, PathBuf},
    process::Command,
};

fn local_path() -> PathBuf {
    root()
        .join(".tools/bin")
        .join(format!("typst{}", env::consts::EXE_SUFFIX))
}

/// 环境诊断与实际编译保持同一查找顺序。查找本身不触发安装。
pub fn locate() -> Option<PathBuf> {
    if let Some(path) = env::var_os("TYPST").filter(|s| !s.is_empty()) {
        // 带目录的路径相对于工作区。单独的程序名仍交给 PATH 查找。
        let path = PathBuf::from(path);
        return Some(if path.components().count() > 1 {
            root().join(path)
        } else {
            path
        });
    }
    let local = local_path();
    if local.is_file() {
        return Some(local);
    }
    Command::new("typst")
        .arg("--version")
        .output()
        .is_ok_and(|out| out.status.success())
        .then(|| PathBuf::from("typst"))
}

pub fn executable() -> io::Result<PathBuf> {
    if let Some(path) = locate() {
        return Ok(path);
    }
    eprintln!("未找到 Typst。正在通过 Cargo 安装到 .tools/，首次下载和编译需要联网，请稍候。");
    run(Command::new(env!("CARGO")).args([
        "install",
        "--locked",
        "--root",
        ".tools",
        "--version",
        "~0.15",
        "typst-cli",
    ]))?;
    Ok(local_path())
}

/// 所有构建与测试使用同一个源码根目录和随仓库分发的字体。
pub fn command(action: &str) -> io::Result<Command> {
    Ok(command_at(&executable()?, action))
}

pub fn command_at(path: &Path, action: &str) -> Command {
    let mut cmd = Command::new(path);
    cmd.current_dir(root()).args([
        action,
        "--root",
        ".",
        "--ignore-system-fonts",
        "--font-path",
        "assets/fonts",
    ]);
    cmd
}
