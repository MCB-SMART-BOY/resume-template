use crate::root;
use resume_bundle::manifest::examples;
use std::{fs, io, path::Path};

pub fn init(full: bool) -> io::Result<()> {
    initialize(root(), full)?;
    let kind = if full { "完整示例" } else { "精简示例" };
    println!("已用{kind}创建 personal/。请先在 personal/profile.typ 修改姓名和联系方式。");
    println!("运行 cargo xtask watch 后打开 resume.pdf。照片可放在 personal/photo.jpg。");
    println!("个人资料和成品默认由 Git 忽略，请另行备份。");
    Ok(())
}

// 编辑器可折叠的 full 区域只供完整示例使用。起稿保留可独立编辑的 Typst 源码。
fn starter(source: &str) -> io::Result<String> {
    let mut out = String::new();
    let mut full = false;
    for line in source.split_inclusive('\n') {
        match line.trim() {
            "// region full" if !full => full = true,
            "// endregion full" if full => full = false,
            "// region full" | "// endregion full" => {
                return Err(io::Error::other("示例中的 full 区域标记不匹配"));
            }
            _ if !full => out.push_str(line),
            _ => {}
        }
    }
    if full {
        return Err(io::Error::other("示例中的 full 区域缺少结束标记"));
    }
    Ok(out)
}

fn initialize(root: &Path, full: bool) -> io::Result<()> {
    let personal = root.join("personal");
    // 先读齐示例，再独占创建目录。已有资料即使只有一个文件也不能覆盖。
    let names = examples()?;
    let files = names
        .iter()
        .map(|file| {
            let source = fs::read_to_string(root.join("example").join(file)).map_err(|e| {
                io::Error::new(
                    e.kind(),
                    format!("无法读取 example/{file}，请先补齐模板文件。{e}"),
                )
            })?;
            if full { Ok(source) } else { starter(&source) }
        })
        .collect::<io::Result<Vec<_>>>()?;
    fs::create_dir(&personal).map_err(|err| {
        if err.kind() == io::ErrorKind::AlreadyExists {
            io::Error::new(
                err.kind(),
                "personal/ 已存在，已保留原文件。直接运行 cargo xtask watch 即可继续编辑。",
            )
        } else {
            err
        }
    })?;
    for (name, data) in names.iter().zip(files) {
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
    for file in examples()? {
        if !dir.join(file).is_file() {
            return Err(io::Error::other(format!(
                "个人资料不完整，缺少 personal/{file}。请参考 example/{file} 补齐。隐藏栏目请在 profile.typ 中调整 sections，保留文件。"
            )));
        }
    }
    Ok(true)
}

#[cfg(test)]
mod tests;
