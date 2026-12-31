use crate::project;
use std::{
    io,
    path::{Path, PathBuf},
};

pub const EXAMPLE: &str = "template.typ";
const PREVIEW: &str = "assets/resume-preview.png";

fn source(name: &Path) -> io::Result<PathBuf> {
    let mut path = name.to_owned();
    if path.extension().is_none() {
        path.set_extension("typ");
    }
    if path.extension().is_none_or(|ext| ext != "typ") || !project().root.join(&path).is_file() {
        return Err(io::Error::other(format!(
            "找不到 Typst 源文件 {}",
            path.display()
        )));
    }
    Ok(path)
}

// 公开示例复用 README 的预览图，个人图片始终留在源文件旁。
fn preview(input: &Path) -> PathBuf {
    if project().root.join(input) == project().root.join(EXAMPLE) {
        PREVIEW.into()
    } else {
        input.with_extension("png")
    }
}

pub fn render(task: &str, file: &Path) -> io::Result<()> {
    let input = source(file)?;
    let action = if task == "watch" { "watch" } else { "compile" };
    let mut cmd = project().compiler(action)?;
    let output = if task == "png" {
        cmd.args(["--ppi", "192", "--pages", "1"]);
        preview(&input)
    } else {
        input.with_extension("pdf")
    };
    project().run(cmd.arg("--").arg(input).arg(&output))?;
    println!("{}", output.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_name_with_or_without_extension() {
        assert_eq!(
            source(Path::new("template")).unwrap(),
            source(Path::new("template.typ")).unwrap()
        );
        assert!(source(Path::new("template.pdf")).is_err());
    }

    #[test]
    fn only_the_public_example_updates_the_readme_preview() {
        assert_eq!(preview(Path::new("./template.typ")), Path::new(PREVIEW));
        assert_eq!(
            preview(Path::new("personal/template.typ")),
            Path::new("personal/template.png")
        );
    }

    fn render_bytes(input: &str, format: &str, args: &[&str]) -> Vec<u8> {
        let result = project()
            .compiler("compile")
            .unwrap()
            .args(args)
            .args(["--format", format, input, "-"])
            .output()
            .unwrap();
        assert!(
            result.status.success() && result.stderr.is_empty(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(!result.stdout.is_empty());
        result.stdout
    }

    #[test]
    fn example_is_one_page() {
        // Typst 只允许将单页 PNG 写入标准输出。
        render_bytes(EXAMPLE, "png", &[]);
    }

    #[test]
    fn packaged_and_local_layouts_match() {
        let sample = "tests/layout.typ";
        let local = render_bytes(sample, "pdf", &[]);
        let packaged = render_bytes(sample, "pdf", &["--input", "use-package=true"]);
        assert!(local == packaged, "通过 Cargo 导入的主题与源码排版不一致");
    }
}
