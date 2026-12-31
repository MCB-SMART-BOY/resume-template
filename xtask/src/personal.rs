use crate::{project, typst::EXAMPLE};
use std::{fs, io, path::Path};

// 个人副本只需要入口和正文，主题与字体仍从项目根目录加载。
const SECTIONS: &[&str] = &["profile", "education", "skills", "projects", "awards"];

pub fn init() -> io::Result<()> {
    copy_example(&project().root.join("personal"))?;
    println!("personal/resume.typ");
    Ok(())
}

fn copy_example(dest: &Path) -> io::Result<()> {
    // 先读齐全部内容，避免因缺少某个栏目留下无法使用的副本。
    let entry = fs::read(project().root.join(EXAMPLE))?;
    let mut sections = Vec::new();
    for name in SECTIONS {
        let file = format!("content/{name}.typ");
        let bytes = fs::read(project().root.join(&file))?;
        sections.push((file, bytes));
    }

    // 只在新目录中写入，重复运行也不会覆盖已编辑的资料。
    fs::create_dir(dest).map_err(|err| {
        if err.kind() == io::ErrorKind::AlreadyExists {
            io::Error::new(err.kind(), "personal 已存在，已保留原文件。")
        } else {
            err
        }
    })?;
    fs::create_dir(dest.join("content"))?;
    for (file, bytes) in sections {
        fs::write(dest.join(file), bytes)?;
    }
    fs::write(dest.join("resume.typ"), entry)
}

#[test]
fn init_keeps_existing_edits() -> io::Result<()> {
    let dest = std::env::temp_dir().join(format!("resume-template-init-{}", std::process::id()));
    copy_example(&dest)?;
    assert_eq!(
        fs::read(dest.join("resume.typ"))?,
        fs::read(project().root.join(EXAMPLE))?
    );
    for name in SECTIONS {
        let file = format!("content/{name}.typ");
        assert_eq!(
            fs::read(dest.join(&file))?,
            fs::read(project().root.join(file))?
        );
    }
    let profile = dest.join("content/profile.typ");
    fs::write(&profile, "edited")?;
    assert_eq!(
        copy_example(&dest).unwrap_err().kind(),
        io::ErrorKind::AlreadyExists
    );
    assert_eq!(fs::read_to_string(profile)?, "edited");
    fs::remove_dir_all(dest)
}
