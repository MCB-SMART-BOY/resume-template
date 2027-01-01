//! 明确请求时才安装技能。与源码更新分开，使旧版客户端也能安全升级。
use super::{UPSTREAM, git, with_repo};
use crate::{root, staged::Staged};
use resume_bundle::agents::{LOCK, MANIFEST, digest, entries, read, verified};
use std::{
    fs,
    io::{self, Write},
    path::Path,
};

pub(crate) fn run(check: bool) -> io::Result<()> {
    if !check && verified(root()).is_err() {
        with_repo(|repo| install(root(), repo, UPSTREAM, LOCK))?;
    }
    let files = verified(root())?;
    println!(
        "✓ AGENTS.md 和 {} 个项目技能已通过公开版指纹检查。",
        (files.len() - 1) / 2
    );
    Ok(())
}

fn install(root: &Path, repo: &Path, url: &str, lock: &str) -> io::Result<()> {
    let mut pending = Vec::new();
    for (path, hash) in entries(lock)? {
        let current = read(root, path)?.as_deref().map(digest);
        if current.as_deref() != Some(hash) {
            pending.push((path, hash, current));
        }
    }
    if pending.is_empty() {
        return Ok(());
    }

    let head = git::fetch(repo, url)?;
    let tree = git::tree(repo, &head)?;
    let upstream = git::run(repo, &["show", &format!("HEAD:{MANIFEST}")])?;
    if entries(&upstream)? != entries(lock)? {
        return Err(io::Error::other(
            "上游技能版本已变化，请先运行 cargo xtask update。",
        ));
    }
    // 只替换可追溯到旧版公开清单的文件。用户自己维护的同名文件一律保留。
    for (path, _, current) in &pending {
        if let Some(hash) = current
            && !previously_shipped(repo, path, hash)?
        {
            return Err(io::Error::other(format!(
                "保留自定义文件 {path}。请先核对并合并冲突，未安装任何技能。"
            )));
        }
    }
    let mut outputs = Vec::new();
    for &(path, hash, _) in &pending {
        if tree.get(path).is_none_or(String::is_empty) {
            return Err(io::Error::other(format!("上游缺少普通文件 {path}")));
        }
        let data = git::run(repo, &["show", &format!("HEAD:{path}")])?;
        if digest(data.as_bytes()) != hash {
            return Err(io::Error::other(format!("上游技能与公开清单不符 {path}")));
        }
        let mut staged = Staged::new(root.join(path))?;
        fs::create_dir_all(staged.target.parent().unwrap())?;
        staged.write(|file| file.write_all(data.as_bytes()))?;
        outputs.push(staged);
    }
    for (path, _, original) in pending {
        if read(root, path)?.as_deref().map(digest) != original {
            return Err(io::Error::other(format!(
                "下载期间 {path} 发生变化，已停止安装"
            )));
        }
    }
    for file in outputs {
        file.install()?;
    }
    Ok(())
}

fn previously_shipped(repo: &Path, path: &str, hash: &str) -> io::Result<bool> {
    let revisions = git::run(
        repo,
        &[
            "log",
            "--first-parent",
            "--format=%H",
            "--skip=1",
            "--diff-filter=AM",
            "--",
            MANIFEST,
        ],
    )?;
    for rev in revisions.lines() {
        let old = git::run(repo, &["show", &format!("{rev}:{MANIFEST}")])?;
        if entries(&old)?.get(path) == Some(&hash) {
            return Ok(true);
        }
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::update::tests::commit;

    #[test]
    fn install_is_explicit_and_preserves_custom_instructions() -> io::Result<()> {
        let dir = std::env::temp_dir().join(format!("resume-skills-{}", std::process::id()));
        fs::create_dir(&dir)?;
        let src = dir.join("upstream");
        let dst = dir.join("my resume");
        let repo = dir.join("git");
        let paths = [
            "AGENTS.md",
            ".agents/skills/resume-test/SKILL.md",
            ".agents/skills/resume-test/agents/openai.yaml",
        ];
        fs::create_dir_all(src.join("crates/bundle"))?;
        fs::create_dir_all(src.join(".agents/skills/resume-test/agents"))?;
        fs::create_dir_all(dst.join(".agents/skills/other"))?;
        fs::write(dst.join(".agents/skills/other/SKILL.md"), b"private")?;
        git::run(&src, &["init", "-q", "-b", "main"])?;
        let publish = |data: &str| -> io::Result<String> {
            let mut lock = String::new();
            for path in paths {
                fs::write(src.join(path), data)?;
                lock.push_str(&format!("{}  {path}\n", digest(data.as_bytes())));
            }
            fs::write(src.join(MANIFEST), &lock)?;
            commit(&src)?;
            Ok(lock)
        };
        let sync = |lock: &str| {
            fs::create_dir(&repo)?;
            let result = install(&dst, &repo, src.to_str().unwrap(), lock);
            fs::remove_dir_all(&repo)?;
            result
        };
        let first = publish("original")?;
        fs::write(dst.join(paths[0]), "custom")?;
        assert!(sync(&first).is_err());
        assert_eq!(fs::read(dst.join(paths[0]))?, b"custom");
        assert!(!dst.join(paths[1]).exists());
        fs::remove_file(dst.join(paths[0]))?;
        sync(&first.replace('\n', "\r\n"))?;
        sync(&first)?;

        let second = publish("updated")?;
        fs::write(dst.join(paths[2]), "override")?;
        assert!(sync(&second).is_err());
        assert_eq!(fs::read(dst.join(paths[0]))?, b"original");
        assert_eq!(fs::read(dst.join(paths[2]))?, b"override");
        fs::write(dst.join(paths[2]), "original")?;
        fs::write(src.join(paths[1]), "unlisted edit")?;
        commit(&src)?;
        assert!(sync(&second).is_err());
        assert_eq!(fs::read(dst.join(paths[0]))?, b"original");
        fs::write(src.join(paths[1]), "updated")?;
        commit(&src)?;
        sync(&second)?;
        for path in paths {
            assert_eq!(fs::read(dst.join(path))?, b"updated");
        }
        assert_eq!(
            fs::read(dst.join(".agents/skills/other/SKILL.md"))?,
            b"private"
        );
        fs::remove_dir_all(dir)
    }
}
