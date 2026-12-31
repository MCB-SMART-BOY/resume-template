use crate::project;
use std::{fs, io, path::Path};

const FILES: &[&str] = &[
    "profile.typ",
    "education.typ",
    "skills.typ",
    "projects.typ",
    "awards.typ",
];

pub fn init() -> io::Result<()> {
    initialize(project().root)?;
    println!(
        "已初始化 personal/。填写五个栏目后运行 cargo xtask watch，照片可放在 personal/photo.jpg。"
    );
    Ok(())
}

fn initialize(root: &Path) -> io::Result<()> {
    let personal = root.join("personal");
    // 先读齐示例，再独占创建目录。已有资料即使只有一个文件也不能覆盖。
    let files = FILES
        .iter()
        .map(|file| fs::read(root.join("example").join(file)))
        .collect::<io::Result<Vec<_>>>()?;
    fs::create_dir(&personal).map_err(|err| {
        if err.kind() == io::ErrorKind::AlreadyExists {
            io::Error::new(err.kind(), "personal/ 已存在，已保留原文件。")
        } else {
            err
        }
    })?;
    for (name, data) in FILES.iter().zip(files) {
        fs::write(personal.join(name), data)?;
    }
    Ok(())
}

/// 只有完全没有个人目录时，才可以默认构建公开示例。
pub fn present(root: &Path) -> io::Result<bool> {
    let dir = root.join("personal");
    match fs::symlink_metadata(&dir) {
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(err) => return Err(err),
        Ok(_) => {}
    }
    for file in FILES {
        if !dir.join(file).is_file() {
            return Err(io::Error::other(format!(
                "个人资料不完整，缺少 personal/{file}。请参考 example/{file} 补齐。"
            )));
        }
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init_creates_one_set_and_preserves_edits() -> io::Result<()> {
        let root = std::env::temp_dir().join(format!("resume-init-{}", std::process::id()));
        fs::create_dir(&root)?;
        assert!(!present(&root)?);
        fs::create_dir(root.join("example"))?;
        for name in FILES {
            fs::copy(
                project().root.join("example").join(name),
                root.join("example").join(name),
            )?;
        }
        initialize(&root)?;
        assert!(present(&root)?);
        for name in FILES {
            assert_eq!(
                fs::read(root.join("personal").join(name))?,
                fs::read(root.join("example").join(name))?
            );
        }
        let profile = root.join("personal/profile.typ");
        fs::write(&profile, "edited")?;
        assert_eq!(
            initialize(&root).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        assert_eq!(fs::read_to_string(&profile)?, "edited");
        fs::remove_file(profile)?;
        assert!(present(&root).is_err());
        fs::remove_dir_all(root)
    }
}
