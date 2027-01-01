//! 智能体入口独立于普通更新清单。只分发经过核对的公开文件，
//! 不遍历用户自己的 .agents/，也不依赖 Git 或全局技能目录。
use crate::manifest::regular_file;
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, io, path::Path};

pub const LOCK: &str = include_str!("../agents.sha256");
pub const MANIFEST: &str = "crates/bundle/agents.sha256";

pub fn digest(data: &[u8]) -> String {
    use std::fmt::Write;
    let mut hex = String::with_capacity(64);
    for byte in Sha256::digest(data) {
        write!(hex, "{byte:02x}").expect("formatting into a String cannot fail");
    }
    hex
}

fn skill(file: &str) -> Option<(&str, &str)> {
    let (name, part) = file.strip_prefix(".agents/skills/")?.split_once('/')?;
    (name.starts_with("resume-")
        && name.len() <= 64
        && name.split('-').all(|word| {
            !word.is_empty()
                && word
                    .bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        })
        && matches!(part, "SKILL.md" | "agents/openai.yaml"))
    .then_some((name, part))
}

pub fn entries(list: &str) -> io::Result<BTreeMap<&str, &str>> {
    let mut files = BTreeMap::new();
    let mut skills = BTreeMap::new();
    for line in list.lines() {
        let (hash, path) = line.split_once("  ").unwrap_or_default();
        if let Some((name, _)) = skill(path) {
            *skills.entry(name).or_insert(0) += 1;
        } else if path != "AGENTS.md" {
            return Err(io::Error::other(format!("非法智能体路径 {path:?}")));
        }
        if hash.len() != 64
            || !hash.bytes().all(|b| b.is_ascii_hexdigit())
            || files.insert(path, hash).is_some()
        {
            return Err(io::Error::other(format!("指纹无效或路径重复 {path}")));
        }
    }
    if !files.contains_key("AGENTS.md") || skills.is_empty() || skills.values().any(|&n| n != 2) {
        return Err(io::Error::other("智能体清单缺少入口、技能或界面说明"));
    }
    Ok(files)
}

pub fn read(root: &Path, path: &str) -> io::Result<Option<Vec<u8>>> {
    regular_file(root, path)?
        .then(|| fs::read(root.join(path)))
        .transpose()
}

pub fn verified(root: &Path) -> io::Result<BTreeMap<&'static str, Vec<u8>>> {
    let files = entries(LOCK)?
        .into_iter()
        .map(|(path, hash)| {
            let data = read(root, path)?.ok_or_else(|| {
                io::Error::other(format!(
                    "缺少 {path}，可用 cargo xtask agents 安装项目技能。"
                ))
            })?;
            if digest(&data) != hash {
                return Err(io::Error::other(format!(
                    "{path} 与公开版不同，拒绝打包自定义指令。请核对 {MANIFEST}。"
                )));
            }
            Ok((path, data))
        })
        .collect::<io::Result<BTreeMap<_, _>>>()?;
    check_links(&files)?;
    Ok(files)
}

// 清单匹配并不代表入口可用。核对本项目的单行元数据约定与三处技能名。
fn check_links(files: &BTreeMap<&str, Vec<u8>>) -> io::Result<()> {
    let text = |path: &str| std::str::from_utf8(&files[path]).map_err(io::Error::other);
    let index = text("AGENTS.md")?;
    for &path in files.keys() {
        let Some((name, "SKILL.md")) = skill(path) else {
            continue;
        };
        let header = text(path)?
            .strip_prefix("---\n")
            .and_then(|s| s.split_once("\n---\n"))
            .map(|(head, _)| head)
            .unwrap_or_default();
        let ui = text(&format!(".agents/skills/{name}/agents/openai.yaml"))?;
        let expected = format!("name: {name}");
        if !index.contains(&format!("]({path})"))
            || !header.lines().any(|l| l == expected)
            || !header.lines().any(|l| {
                l.strip_prefix("description: ")
                    .is_some_and(|s| !s.trim().is_empty())
            })
            || !ui.lines().any(|l| {
                l.trim_start().starts_with("default_prompt: ") && l.contains(&format!("${name} "))
            })
        {
            return Err(io::Error::other(format!(
                "请核对 AGENTS.md、{path} 与界面提示中的技能名称和说明"
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skill_name_must_match_the_index_and_invocation() {
        let mut files = BTreeMap::from([
            (
                "AGENTS.md",
                b"[test](.agents/skills/resume-test/SKILL.md)".to_vec(),
            ),
            (
                ".agents/skills/resume-test/SKILL.md",
                b"---\nname: resume-test\ndescription: Test\n---\n".to_vec(),
            ),
            (
                ".agents/skills/resume-test/agents/openai.yaml",
                b"  default_prompt: $resume-test this".to_vec(),
            ),
        ]);
        check_links(&files).unwrap();
        for path in files.keys().copied().collect::<Vec<_>>() {
            let saved = files.insert(path, b"missing".to_vec()).unwrap();
            assert!(check_links(&files).is_err(), "{path}");
            files.insert(path, saved);
        }
    }

    #[test]
    fn only_complete_public_skills_are_accepted() {
        let files = entries(LOCK).unwrap();
        let hash = files["AGENTS.md"];
        for path in [
            "personal/profile.typ",
            "README.md",
            ".github/workflows/release.yml",
            ".agents/skills/resume-../SKILL.md",
            ".agents/skills/resume-a/../../personal",
            ".agents/skills/resume-a/agents/config.yaml",
            ".agents/skills/user/SKILL.md",
            ".agents/skills/resume-a/SKILL.md",
            "AGENTS.md",
        ] {
            assert!(
                entries(&format!("{LOCK}{hash}  {path}\n")).is_err(),
                "{path}"
            );
        }
        assert!(entries("").is_err());
        assert!(entries(&LOCK.replace(hash, "bad")).is_err());
    }
}
