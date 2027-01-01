use crate::{
    document::{Document, Format},
    root,
};
use std::{
    fs, io,
    io::Write,
    path::{Path, PathBuf},
};

pub fn publish(document: Document) -> io::Result<()> {
    let pdf = document.compile(Format::Pdf)?;
    let png = document.compile(Format::Png)?;
    save(root(), &document, &pdf, &png)?;
    if document == Document::Personal {
        println!("✓ 个人简历已就绪。投递使用 resume.pdf，首页预览为 resume.png。");
    } else {
        println!("✓ 公开模板打包完成。ZIP 使用 example/ 虚构示例。");
    }
    Ok(())
}

// 所有编译、压缩和临时文件写入都完成后才开始替换成品。
fn save(root: &Path, document: &Document, pdf: &[u8], png: &[u8]) -> io::Result<()> {
    let mut outputs = Vec::new();
    // 在个人仓库执行 package 时，只生成公开 ZIP，保留工作区中的预览。
    if *document != Document::Example || !root.join("personal").try_exists()? {
        for (format, bytes) in [(Format::Pdf, pdf), (Format::Png, png)] {
            let mut output = Staged::new(root.join(document.output(format)))?;
            if !output.target.try_exists()? || fs::read(&output.target)? != bytes {
                output.write(|file| file.write_all(bytes))?;
            }
            outputs.push(output);
        }
    }
    if *document == Document::Example {
        let dist = root.join("target/dist");
        fs::create_dir_all(&dist)?;
        let mut archive = Staged::new(dist.join("resume-template-typst.zip"))?;
        archive.write(|file| resume_bundle::write_zip(root, file, pdf, png))?;
        outputs.push(archive);
    }
    for output in outputs {
        output.install()?;
    }
    Ok(())
}

struct Staged {
    target: PathBuf,
    temp: Option<PathBuf>,
}

impl Staged {
    fn new(target: PathBuf) -> io::Result<Self> {
        match target.symlink_metadata() {
            Ok(info) if !info.is_file() => {
                return Err(io::Error::other(format!(
                    "成品路径不是普通文件 {}",
                    target.display()
                )));
            }
            Ok(_) => {}
            Err(err) if err.kind() == io::ErrorKind::NotFound => {}
            Err(err) => return Err(err),
        }
        Ok(Self { target, temp: None })
    }

    fn write(&mut self, write: impl FnOnce(&mut fs::File) -> io::Result<()>) -> io::Result<()> {
        let temp = self
            .target
            .with_added_extension(format!("{}.tmp", std::process::id()));
        let mut file = fs::File::create_new(&temp)?;
        self.temp = Some(temp);
        write(&mut file)?;
        file.sync_all()
    }

    fn install(mut self) -> io::Result<()> {
        if let Some(temp) = &self.temp {
            fs::rename(temp, &self.target)?;
            self.temp = None;
        }
        println!("{}", self.target.display());
        Ok(())
    }
}

impl Drop for Staged {
    fn drop(&mut self) {
        if let Some(temp) = &self.temp {
            let _ = fs::remove_file(temp);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_preview_preserves_previous_pdf() -> io::Result<()> {
        let dir = std::env::temp_dir().join(format!("resume-release-{}", std::process::id()));
        fs::create_dir(&dir)?;
        fs::write(dir.join("resume.pdf"), b"previous")?;
        fs::create_dir(dir.join("resume.png"))?;
        assert!(save(&dir, &Document::Personal, b"new", b"preview").is_err());
        assert_eq!(fs::read(dir.join("resume.pdf"))?, b"previous");
        assert_eq!(fs::read_dir(&dir)?.count(), 2);
        fs::remove_dir(dir.join("resume.png"))?;
        save(&dir, &Document::Personal, b"new", b"preview")?;
        assert_eq!(fs::read(dir.join("resume.pdf"))?, b"new");
        assert_eq!(fs::read(dir.join("resume.png"))?, b"preview");
        fs::remove_dir_all(dir)
    }

    #[test]
    fn incomplete_package_leaves_all_outputs_untouched() -> io::Result<()> {
        let dir = std::env::temp_dir().join(format!("resume-package-{}", std::process::id()));
        fs::create_dir(&dir)?;
        fs::create_dir(dir.join("assets"))?;
        fs::create_dir_all(dir.join("target/dist"))?;
        let outputs = [
            "template.pdf",
            "assets/resume-preview.png",
            "target/dist/resume-template-typst.zip",
        ];
        for name in outputs {
            fs::write(dir.join(name), b"previous")?;
        }
        // 模拟示例编译成功，但公开源码不完整。
        assert!(save(&dir, &Document::Example, b"new", b"preview").is_err());
        for name in outputs {
            let target = dir.join(name);
            assert_eq!(fs::read(&target)?, b"previous");
            assert!(
                !target
                    .with_added_extension(format!("{}.tmp", std::process::id()))
                    .exists()
            );
        }
        fs::remove_dir_all(dir)
    }
}
