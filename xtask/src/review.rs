//! 个人简历的只读预检。只输出位置和原因，不把姓名、电话和正文复制到日志。
use crate::{compiler, document::Document, personal, root};
use resume_bundle::manifest::examples;
use std::{fs, io, path::Path};

pub fn run() -> io::Result<()> {
    if !personal::present(root())? {
        return Err(io::Error::other(
            "尚无 personal/。要起稿请运行 cargo xtask init。",
        ));
    }
    let hits = scan(root())?;
    let typst = compiler::locate().ok_or_else(|| {
        io::Error::other("尚未找到 Typst。请设置 TYPST 或运行 cargo xtask tools。")
    })?;
    let layout = Document::Personal.layout(&typst).map_err(|_| {
        io::Error::other("个人简历试排失败。请在本地运行 cargo xtask doctor 查看详情。")
    })?;
    println!("个人简历 · {layout}");
    if hits != 0 {
        return Err(io::Error::other(format!(
            "发现 {hits} 行疑似示例。请逐项核实，无需删除真实的相同内容。"
        )));
    }
    println!("未命中示例特征。请再核实事实、联系方式、链接和最终版面。");
    Ok(())
}

fn scan(root: &Path) -> io::Result<usize> {
    let mut hits = 0;
    for name in examples()? {
        let sample = fs::read_to_string(root.join("example").join(name))?;
        let data = fs::read_to_string(root.join("personal").join(name))?;
        let lines: Vec<_> = data
            .lines()
            .enumerate()
            .filter(|(_, line)| suspicious(line, &sample))
            .map(|(i, _)| (i + 1).to_string())
            .collect();
        if !lines.is_empty() {
            hits += lines.len();
            println!("  personal/{name} · 请核对第 {} 行", lines.join("、"));
        }
    }
    Ok(hits)
}

fn suspicious(line: &str, sample: &str) -> bool {
    let line = line.trim();
    if line.starts_with("//") || line.starts_with("#import") {
        return false;
    }
    // 保留演示标识的局部改写，以及尚未改过的长段技能、贡献和荣誉。
    let marker = [
        "八爪猫",
        "八爪科技大学",
        "octocat",
        "888-8888",
        "example.com",
        "OctoScope",
        "InkMQ",
        "ReefDB",
        "GitFlix",
        "OctoStudio",
        "章小鱼实验室",
        "珊瑚数据站",
    ]
    .iter()
    .any(|key| line.contains(key));
    marker
        || (line.chars().count() >= 20
            && !line.starts_with("#section")
            && !line.starts_with("role:")
            && sample.lines().any(|s| s.trim() == line))
}

#[test]
fn recognises_edited_examples_but_ignores_shared_syntax() {
    let sample = include_str!("../../example/skills.typ");
    assert!(sample.lines().any(|line| suspicious(line, sample)));
    assert!(suspicious("  name: \"八爪猫同学\",", sample));
    assert!(suspicious(
        "contact(\"link\", \"新项目\", url: \"https://example.com\")",
        sample
    ));
    for line in [
        "// 八爪猫",
        "#section(\"技术能力\", \"SKILLS\")[",
        "#import \"/resume.typ\": section, skills",
        "  body-size: 8.5pt,",
    ] {
        assert!(!suspicious(line, sample), "{line}");
    }
}
