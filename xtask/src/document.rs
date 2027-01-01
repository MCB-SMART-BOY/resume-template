use crate::{compiler, personal, root, run};
use resume_bundle::manifest::PREVIEW;
use std::{
    io,
    path::{Path, PathBuf},
    process::Command,
};

const ENTRY: &str = "template.typ";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Pdf,
    Png,
}

impl Format {
    fn extension(self) -> &'static str {
        match self {
            Self::Pdf => "pdf",
            Self::Png => "png",
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Document {
    Example,
    Personal,
    File(PathBuf),
}

impl Document {
    pub fn select(input: Option<&str>) -> io::Result<Self> {
        let Some(input) = input else {
            return Ok(if personal::present(root())? {
                Self::Personal
            } else {
                Self::Example
            });
        };
        let mut path = PathBuf::from(input);
        if path.extension().is_none() {
            path.set_extension("typ");
        }
        let source = root().join(&path);
        if source == root().join(ENTRY) {
            return Ok(Self::Example);
        }
        if source == root().join("resume.typ") {
            return Err(io::Error::other(
                "resume.typ 是组件入口，生成简历请直接运行 cargo xtask build。",
            ));
        }
        if path.extension().is_none_or(|ext| ext != "typ") || !source.is_file() {
            return Err(io::Error::other(format!(
                "找不到 Typst 源文件 {}",
                path.display()
            )));
        }
        Ok(Self::File(path))
    }

    fn source(&self) -> &Path {
        match self {
            Self::File(path) => path,
            _ => Path::new(ENTRY),
        }
    }

    pub fn output(&self, format: Format) -> PathBuf {
        match self {
            Self::Personal => Path::new("resume").with_extension(format.extension()),
            Self::Example if format == Format::Png => PREVIEW.into(),
            _ => self.source().with_extension(format.extension()),
        }
    }

    fn command(&self, format: Format, watch: bool) -> io::Result<Command> {
        let mut cmd = compiler::command(if watch { "watch" } else { "compile" })?;
        if *self == Self::Personal {
            cmd.args(["--input", "personal=true"]);
            if root().join("personal/photo.jpg").is_file() {
                cmd.args(["--input", "photo=/personal/photo.jpg"]);
            }
        }
        cmd.args(["--format", format.extension()]);
        if format == Format::Png {
            cmd.args(["--ppi", "192", "--pages", "1"]);
        }
        cmd.arg("--").arg(self.source());
        Ok(cmd)
    }

    pub fn render(&self, format: Format, watch: bool) -> io::Result<()> {
        let output = self.output(format);
        run(self.command(format, watch)?.arg(&output))?;
        println!("{}", output.display());
        Ok(())
    }

    /// 检查与发布先编译到内存，拒绝带有警告或格式不符的输出。
    pub fn compile(&self, format: Format) -> io::Result<Vec<u8>> {
        let result = self.command(format, false)?.arg("-").output()?;
        if !result.status.success() || !result.stderr.is_empty() {
            return Err(io::Error::other(format!(
                "Typst 编译 {} 未通过检查（{}）\n{}",
                self.source().display(),
                result.status,
                String::from_utf8_lossy(&result.stderr)
            )));
        }
        let signature: &[u8] = match format {
            Format::Pdf => b"%PDF-",
            Format::Png => b"\x89PNG\r\n\x1a\n",
        };
        if !result.stdout.starts_with(signature) {
            return Err(io::Error::other(format!(
                "Typst 未生成有效的 {} 文件",
                format.extension()
            )));
        }
        Ok(result.stdout)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Format::{Pdf, Png};

    #[test]
    fn explicit_example_and_personal_outputs_are_separate() -> io::Result<()> {
        for name in ["template", "./template.typ"] {
            assert_eq!(Document::select(Some(name))?, Document::Example);
        }
        assert!(Document::select(Some("resume.typ")).is_err());
        assert!(Document::select(Some("template.pdf")).is_err());
        assert_eq!(Document::Personal.output(Pdf), Path::new("resume.pdf"));
        assert_eq!(Document::Personal.output(Png), Path::new("resume.png"));
        assert_eq!(Document::Example.output(Pdf), Path::new("template.pdf"));
        assert_eq!(Document::Example.output(Png), Path::new(PREVIEW));
        Ok(())
    }

    #[test]
    fn example_is_one_page() -> io::Result<()> {
        // 不传 --pages。多页文档不能作为一幅 PNG 写到标准输出。
        let result = compiler::command("compile")?
            .args(["--format", "png", ENTRY, "-"])
            .output()?;
        assert!(
            result.status.success() && result.stderr.is_empty(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        Ok(())
    }

    #[test]
    fn layout_and_accepted_inputs() -> io::Result<()> {
        for sample in ["tests/layout.typ", "tests/inputs.typ"] {
            Document::select(Some(sample))?.compile(Pdf)?;
        }
        Ok(())
    }

    #[test]
    fn malformed_inputs_fail_with_a_useful_message() -> io::Result<()> {
        for (case, expected) in [
            ("role", "roel"),
            ("section", "asdie"),
            ("skills-name", "lable"),
            ("skills", "短标题和正文需要恰好两项"),
            ("awards", "日期和荣誉需要恰好两项"),
            ("title", "entry 缺少标题"),
            ("pages", "内容超过一页 A4"),
        ] {
            let result = compiler::command("compile")?
                .args([
                    "--input",
                    &format!("case={case}"),
                    "--format",
                    "pdf",
                    "tests/inputs.typ",
                    "-",
                ])
                .output()?;
            let diagnostic = String::from_utf8_lossy(&result.stderr);
            assert!(
                !result.status.success() && diagnostic.contains(expected),
                "{case}: {diagnostic}"
            );
        }
        Ok(())
    }
}
