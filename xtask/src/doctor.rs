//! 只读环境检查。没有可用的 Typst 时也不要触发安装。
use crate::{compiler, document::Document, root};
use resume_bundle::manifest::{FILES, regular_file, sources};
use std::{io, path::Path, process::Command};

fn version(program: &Path) -> Option<String> {
    let result = Command::new(program)
        .current_dir(root())
        .arg("--version")
        .output()
        .ok()?;
    let line = String::from_utf8_lossy(&result.stdout)
        .lines()
        .next()?
        .trim()
        .to_owned();
    (result.status.success() && !line.is_empty()).then_some(line)
}

pub fn run() -> io::Result<()> {
    let mut problems = Vec::new();
    println!("环境检查");
    for tool in ["rustc", env!("CARGO")] {
        match version(Path::new(tool)) {
            Some(info) => println!("  ✓ {info}"),
            None => problems.push(format!("无法运行 {tool}，请检查 Rust stable 和 PATH。")),
        }
    }
    if let Some(info) = version(Path::new("git")) {
        println!("  ✓ {info}");
    } else {
        println!("  · 未找到 Git。个人导出可用，更新模板和工程测试需要 Git。");
    }
    let typst = compiler::locate();
    if let Some(path) = &typst {
        match version(path) {
            Some(info) if info.starts_with("typst ") => {
                println!("  ✓ {info}（{}）", path.display());
                if !info.starts_with("typst 0.15.") {
                    println!(
                        "  · 本模板使用 Typst 0.15.x 验证。遇到兼容问题可通过 TYPST 指定该版本。"
                    );
                }
            }
            _ => problems.push(format!(
                "无法运行 {}，请检查 TYPST 或本地安装。",
                path.display()
            )),
        }
    } else {
        println!("  · 未找到 Typst。首次编译会通过 Cargo 安装，也可提前安装 Typst 0.15.x。");
    }

    let mut fonts = 0;
    for font in sources(FILES)?
        .into_iter()
        .filter(|s| s.ends_with(".ttf") || s.ends_with(".otf"))
    {
        if regular_file(root(), font)? && root().join(font).metadata()?.len() > 0 {
            fonts += 1;
        } else {
            problems.push(format!("缺少字体或字体为空 {font}，请从同版模板恢复。"));
        }
    }
    println!("  · 检测到 {fonts} 个随附字体文件");

    let current = Document::select(None);
    let next = match &current {
        Ok(Document::Personal) => {
            println!("  ✓ personal/ 资料文件齐全");
            if root().join("personal/photo.jpg").is_file() {
                println!("  ✓ 找到 personal/photo.jpg");
            } else {
                println!("  · 未放置 personal/photo.jpg，照片可选。");
            }
            "运行 cargo xtask watch，打开 resume.pdf。"
        }
        Ok(_) => {
            println!("  · 当前使用 example/ 公开示例。");
            "运行 cargo xtask init 创建个人资料。"
        }
        Err(err) => {
            problems.push(err.to_string());
            ""
        }
    };

    if problems.is_empty()
        && let (Some(path), Ok(doc)) = (typst, current)
    {
        match doc.layout(&path) {
            Ok(info) => println!("  ✓ {}试排通过，{info}", doc.label()),
            Err(e) => problems.push(format!("试排失败，请检查 Typst 版本和资料。\n{e}")),
        }
    }
    if !problems.is_empty() {
        return Err(io::Error::other(format!(
            "需要处理的问题\n  × {}",
            problems.join("\n  × ")
        )));
    }
    println!("\n{next}");
    Ok(())
}
