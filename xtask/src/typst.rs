use crate::{personal, project};
use resume_bundle::PREVIEW;
use std::{
    fs, io,
    path::{Path, PathBuf},
    process::Command,
};

const ENTRY: &str = "template.typ";

#[derive(Debug, PartialEq)]
pub enum Document {
    Example,
    Personal,
    File(PathBuf),
}

impl Document {
    pub fn select(input: Option<&str>) -> io::Result<Self> {
        let root = project().root;
        if let Some(input) = input {
            let mut path = PathBuf::from(input);
            if path.extension().is_none() {
                path.set_extension("typ");
            }
            if root.join(&path) == root.join(ENTRY) {
                return Ok(Self::Example);
            }
            if root.join(&path) == root.join("resume.typ") {
                return Err(io::Error::other(
                    "resume.typ 是组件入口，生成简历请直接运行 cargo xtask build。",
                ));
            }
            if path.extension().is_none_or(|ext| ext != "typ") || !root.join(&path).is_file() {
                return Err(io::Error::other(format!(
                    "找不到 Typst 源文件 {}",
                    path.display()
                )));
            }
            return Ok(Self::File(path));
        }
        Ok(if personal::present(root)? {
            Self::Personal
        } else {
            Self::Example
        })
    }

    fn source(&self) -> &Path {
        match self {
            Self::File(path) => path,
            _ => Path::new(ENTRY),
        }
    }

    fn output(&self, format: &str) -> PathBuf {
        match self {
            Self::Personal => Path::new("resume").with_extension(format),
            Self::Example if format == "png" => PREVIEW.into(),
            _ => self.source().with_extension(format),
        }
    }

    fn compiler(&self, action: &str, format: &str) -> io::Result<Command> {
        let mut cmd = project().compiler(action)?;
        if *self == Self::Personal {
            cmd.args(["--input", "personal=true"]);
            if project().root.join("personal/photo.jpg").is_file() {
                cmd.args(["--input", "photo=/personal/photo.jpg"]);
            }
        }
        cmd.args(["--format", format]);
        if format == "png" {
            cmd.args(["--ppi", "192", "--pages", "1"]);
        }
        Ok(cmd)
    }

    pub fn render(&self, task: &str) -> io::Result<()> {
        let action = if task == "watch" { "watch" } else { "compile" };
        let format = if task == "png" { "png" } else { "pdf" };
        let output = self.output(format);
        let mut cmd = self.compiler(action, format)?;
        project().run(cmd.arg("--").arg(self.source()).arg(&output))?;
        println!("{}", output.display());
        Ok(())
    }

    // 检查与发布先在内存中编译，遇到警告或单页检查失败时保留原成品。
    pub fn checked_pdf(&self) -> io::Result<Vec<u8>> {
        let mut cmd = self.compiler("compile", "pdf")?;
        let pdf = compile(&mut cmd, self.source())?;
        if !pdf.starts_with(b"%PDF-") {
            return Err(io::Error::other("Typst 未生成有效的 PDF 文件头"));
        }
        Ok(pdf)
    }

    fn checked_png(&self) -> io::Result<Vec<u8>> {
        compile(&mut self.compiler("compile", "png")?, self.source())
    }
}

fn compile(cmd: &mut Command, input: &Path) -> io::Result<Vec<u8>> {
    let result = cmd.arg("--").arg(input).arg("-").output()?;
    if !result.status.success() || !result.stderr.is_empty() || result.stdout.is_empty() {
        return Err(io::Error::other(format!(
            "Typst 编译 {} 未通过检查（{}）\n{}",
            input.display(),
            result.status,
            String::from_utf8_lossy(&result.stderr)
        )));
    }
    Ok(result.stdout)
}

pub fn release() -> io::Result<()> {
    let current = Document::select(None)?;
    project().check()?;
    if current == Document::Example {
        return package();
    }
    // 两份成品都编译成功后再写入，README 本身始终由用户维护。
    let pdf = current.checked_pdf()?;
    let png = current.checked_png()?;
    for (format, bytes) in [("pdf", pdf), ("png", png)] {
        let output = current.output(format);
        fs::write(project().root.join(&output), bytes)?;
        println!("{}", output.display());
    }
    Ok(())
}

pub fn package() -> io::Result<()> {
    // 即使 personal/ 存在或尚未写完，ZIP 也只使用公开示例。
    let example = Document::Example;
    let pdf = example.checked_pdf()?;
    let png = example.checked_png()?;
    let root = project().root;
    if !root.join("personal").try_exists()? {
        fs::write(root.join(example.output("pdf")), &pdf)?;
        fs::write(root.join(PREVIEW), &png)?;
    }
    resume_bundle::package(root, &pdf, &png)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_example_and_personal_outputs_are_separate() -> io::Result<()> {
        for name in ["template", "./template.typ"] {
            assert_eq!(Document::select(Some(name))?, Document::Example);
        }
        assert!(Document::select(Some("resume.typ")).is_err());
        assert!(Document::select(Some("template.pdf")).is_err());
        assert_eq!(Document::Personal.output("pdf"), Path::new("resume.pdf"));
        assert_eq!(Document::Personal.output("png"), Path::new("resume.png"));
        assert_eq!(Document::Example.output("pdf"), Path::new("template.pdf"));
        assert_eq!(Document::Example.output("png"), Path::new(PREVIEW));
        Ok(())
    }

    #[test]
    fn example_is_one_page() -> io::Result<()> {
        // Typst 只允许将单页 PNG 写入标准输出，不指定 --pages。
        let mut cmd = project().compiler("compile")?;
        cmd.args(["--format", "png"]);
        compile(&mut cmd, Path::new(ENTRY))?;
        Ok(())
    }

    #[test]
    fn packaged_and_local_layouts_match() -> io::Result<()> {
        let sample = Path::new("tests/layout.typ");
        let mut local = project().compiler("compile")?;
        let mut packaged = project().compiler("compile")?;
        packaged.args(["--input", "use-package=true"]);
        let local = compile(local.args(["--format", "pdf"]), sample)?;
        let packaged = compile(packaged.args(["--format", "pdf"]), sample)?;
        assert!(local == packaged, "通过 Cargo 导入的主题与源码排版不一致");
        Ok(())
    }
}
