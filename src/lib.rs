//! 让使用此模板的 Cargo 工作区共用 Typst 编译器、字体和检查流程。
use std::{
    env, io,
    path::{Path, PathBuf},
    process::Command,
};

// Typst 通过 sys.inputs 获取包名，调用方无需再维护一份版本号。
const TEMPLATE_INPUT: &str = concat!(
    "resume-template=@local/",
    env!("CARGO_PKG_NAME"),
    ":",
    env!("CARGO_PKG_VERSION")
);

/// 项目根目录属于调用方。模板和字体始终从本 crate 加载。
pub struct Project<'a> {
    pub root: &'a Path,
}

impl<'a> Project<'a> {
    /// 由调用方传入其 xtask 的 `env!("CARGO_MANIFEST_DIR")`。
    pub fn from_xtask(manifest: &'a str) -> Self {
        Self {
            root: Path::new(manifest)
                .parent()
                .expect("xtask 必须位于工作区根目录下"),
        }
    }

    pub fn run(&self, command: &mut Command) -> io::Result<()> {
        let status = command.current_dir(self.root).status()?;
        if !status.success() {
            return Err(io::Error::other(format!("{command:?} 退出，{status}")));
        }
        Ok(())
    }

    pub fn cargo(&self, args: &[&str]) -> io::Result<()> {
        self.run(Command::new(env!("CARGO")).args(args))
    }

    pub fn check(&self) -> io::Result<()> {
        self.cargo(&["fmt", "--all", "--", "--check"])?;
        self.cargo(&[
            "clippy",
            "--locked",
            "--workspace",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ])?;
        self.test()
    }

    pub fn test(&self) -> io::Result<()> {
        self.run(
            Command::new(env!("CARGO"))
                .args(["test", "--locked", "--workspace"])
                .env("TYPST", self.executable()?),
        )
    }

    pub fn executable(&self) -> io::Result<PathBuf> {
        if let Some(path) = env::var_os("TYPST").filter(|s| !s.is_empty()) {
            return Ok(path.into());
        }
        let local = self
            .root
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
        self.cargo(&[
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

    /// 保持调用方的文件边界，避免放宽 Typst 根目录来引用外部主题。
    pub fn compiler(&self, action: &str) -> io::Result<Command> {
        let mut cmd = Command::new(self.executable()?);
        cmd.current_dir(self.root)
            .arg(action)
            .args(["--root", ".", "--ignore-system-fonts", "--font-path"])
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/fonts"))
            .args(["--package-path", env!("OUT_DIR"), "--input", TEMPLATE_INPUT]);
        Ok(cmd)
    }
}
