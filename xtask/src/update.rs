use crate::project;
use resume_bundle::{FILES, MANIFEST, PREVIEW, regular_file, sources};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs, io,
    path::Path,
    process::Command,
};

const UPSTREAM: &str = "https://github.com/MCB-SMART-BOY/resume-template.git";

pub fn run(check: bool) -> io::Result<()> {
    let repo = env::temp_dir().join(format!("resume-template-update-{}", std::process::id()));
    fs::create_dir(&repo)?;
    // 只在临时仓库中接收上游对象，不给个人仓库添加远端、分支或提交。
    let result = sync(project().root, &repo, UPSTREAM, FILES, check);
    let cleanup = fs::remove_dir_all(repo);
    result.and(cleanup)
}

fn git(dir: &Path, args: &[&str]) -> io::Result<String> {
    let output = Command::new("git")
        .current_dir(dir)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env("GIT_TERMINAL_PROMPT", "0")
        .args(args)
        .output()
        .map_err(|e| io::Error::other(format!("无法运行 Git，请确认已安装 Git（{e}）")))?;
    if !output.status.success() {
        return Err(io::Error::other(format!(
            "git {} 失败，{}",
            args[0],
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }
    String::from_utf8(output.stdout).map_err(io::Error::other)
}

type Tree = BTreeMap<String, String>;

fn tree(repo: &Path, rev: &str) -> io::Result<Tree> {
    let mut files = Tree::new();
    for line in git(repo, &["ls-tree", "-r", rev])?.lines() {
        let (meta, name) = line
            .split_once('\t')
            .ok_or_else(|| io::Error::other("无法读取 Git 文件列表"))?;
        let oid = meta
            .strip_prefix("100644 blob ")
            .or_else(|| meta.strip_prefix("100755 blob "));
        // 保留非普通文件的路径，避免把上游改成符号链接的文件误判为删除。
        files.insert(name.to_owned(), oid.unwrap_or_default().to_owned());
    }
    Ok(files)
}

fn local_tree(root: &Path, paths: &BTreeSet<&str>) -> io::Result<Tree> {
    for file in paths {
        if !regular_file(root, file)? {
            return Err(io::Error::other(format!(
                "本地模板文件缺失 {file}，已停止更新"
            )));
        }
    }
    let mut args = vec!["hash-object", "--no-filters", "--"];
    args.extend(paths);
    let ids = git(root, &args)?;
    if ids.lines().count() != paths.len() {
        return Err(io::Error::other("无法核对完整的本地模板"));
    }
    Ok(paths
        .iter()
        .zip(ids.lines())
        .map(|(&name, id)| (name.to_owned(), id.to_owned()))
        .collect())
}

// 以整份清单的内容识别版本，兼容独立的个人 Git 历史和从 ZIP 解压的目录。
// 连已经提交到个人仓库的样式修改也要保留，不能仅依赖 git status。
fn baseline(repo: &Path, local: &Tree) -> io::Result<(String, Tree)> {
    let mut closest = local.keys().collect::<Vec<_>>();
    for rev in git(repo, &["rev-list", "--first-parent", "HEAD"])?.lines() {
        let upstream = tree(repo, rev)?;
        if !upstream.contains_key(MANIFEST) {
            break;
        }
        let different: Vec<_> = local
            .keys()
            .filter(|file| upstream.get(*file) != local.get(*file))
            .collect();
        if different.is_empty() {
            return Ok((rev.to_owned(), upstream));
        }
        if different.len() < closest.len() {
            closest = different;
        }
    }
    let names: Vec<_> = closest.into_iter().map(String::as_str).collect();
    Err(io::Error::other(format!(
        "本地模板与上游版本不一致，未写入任何文件。请先保留并处理这些修改：{}",
        names.join("、")
    )))
}

fn sync(root: &Path, repo: &Path, url: &str, list: &str, check: bool) -> io::Result<()> {
    let mut current = sources(list)?;
    current.insert(PREVIEW);
    let local = local_tree(root, &current)?;
    git(
        repo,
        &[
            "clone",
            "--quiet",
            "--bare",
            "--single-branch",
            "--branch",
            "main",
            "--no-tags",
            "--filter=blob:none",
            "--",
            url,
            ".",
        ],
    )?;
    let head = git(repo, &["rev-parse", "HEAD"])?;
    let (base, previous) = baseline(repo, &local)?;
    if head.trim() == base {
        println!("模板已是最新版本 main@{}。", &base[..10]);
        return Ok(());
    }

    let latest = tree(repo, "HEAD")?;
    let manifest = if latest.get(MANIFEST) == local.get(MANIFEST) {
        list.to_owned()
    } else {
        git(repo, &["show", &format!("HEAD:{MANIFEST}")])?
    };
    let mut incoming = sources(&manifest)?;
    incoming.insert(PREVIEW);
    let mut changes = Vec::new();
    for &file in current.union(&incoming) {
        let old = current.contains(file);
        let new = incoming.contains(file);
        if old != previous.contains_key(file)
            || new != latest.contains_key(file)
            || latest.get(file).is_some_and(String::is_empty)
        {
            return Err(io::Error::other(format!("上游源码和模板清单不一致 {file}")));
        }
        if old && new && local.get(file) == latest.get(file) {
            continue;
        }
        if !old && regular_file(root, file)? {
            return Err(io::Error::other(format!(
                "新模板文件与本地文件冲突 {file}，已停止更新"
            )));
        }
        let action = if !old {
            "新增"
        } else if !new {
            "删除"
        } else {
            "修改"
        };
        println!("{action}  {file}");
        changes.push(file);
    }
    println!(
        "模板 {} → main@{}，共 {} 个文件。",
        &base[..10],
        &head[..10],
        changes.len()
    );
    if changes.is_empty() || check {
        return Ok(());
    }

    apply(root, repo, &base, &changes, &current, &local)?;
    println!("模板已更新。运行 cargo xtask release 检查并生成 PDF。");
    Ok(())
}

// Git 先校验整份补丁再应用。只允许清单中的精确路径，不触碰个人仓库的暂存区。
fn apply(
    root: &Path,
    repo: &Path,
    base: &str,
    changes: &[&str],
    current: &BTreeSet<&str>,
    local: &Tree,
) -> io::Result<()> {
    let mut diff = vec![
        "diff",
        "--binary",
        "--no-color",
        "--src-prefix=a/",
        "--dst-prefix=b/",
        "--no-renames",
        "--no-ext-diff",
        "--no-textconv",
        "--output=update.patch",
        base,
        "HEAD",
        "--",
    ];
    diff.extend(changes);
    git(repo, &diff)?;
    if local_tree(root, current)? != *local {
        return Err(io::Error::other("下载期间本地模板发生了变化，已停止更新"));
    }
    let includes: Vec<_> = changes.iter().map(|p| format!("--include={p}")).collect();
    let patch = repo.join("update.patch");
    let mut args = vec!["apply", "--no-index", "--whitespace=nowarn"];
    args.extend(includes.iter().map(String::as_str));
    args.push(
        patch
            .to_str()
            .ok_or_else(|| io::Error::other("临时目录路径无效"))?,
    );
    git(root, &args)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use resume_bundle::README;

    fn commit(dir: &Path) -> io::Result<()> {
        git(dir, &["add", "-f", "."])?;
        git(
            dir,
            &[
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.invalid",
                "-c",
                "commit.gpgSign=false",
                "commit",
                "-qm",
                "test",
            ],
        )?;
        Ok(())
    }

    #[test]
    fn update_checks_conflicts_and_only_changes_template_files() -> io::Result<()> {
        let tmp = env::temp_dir().join(format!("resume-sync-test-{}", std::process::id()));
        fs::create_dir(&tmp)?;
        let src = tmp.join("upstream");
        let dst = tmp.join("personal copy");
        let repo = tmp.join("fetch");
        let old = "crates/bundle/files.txt\ntheme/old.typ\nREADME.md\n";
        let new = old.replace("old.typ", "new.typ");
        for dir in [&src, &dst] {
            for folder in ["crates/bundle", "assets", "theme", "personal"] {
                fs::create_dir_all(dir.join(folder))?;
            }
            fs::write(dir.join(MANIFEST), old)?;
            fs::write(dir.join(PREVIEW), [0, 1])?;
            fs::write(dir.join("theme/old.typ"), "old")?;
            fs::write(dir.join(README), "v1")?;
        }
        git(&src, &["init", "-q", "-b", "main"])?;
        commit(&src)?;
        fs::write(src.join(MANIFEST), &new)?;
        fs::write(src.join(PREVIEW), [0, 2])?;
        fs::remove_file(src.join("theme/old.typ"))?;
        fs::write(src.join("theme/new.typ"), "new")?;
        fs::write(src.join(README), "v2")?;
        let homepage = "[![我的简历](./resume.png)](./resume.pdf)";
        fs::write(dst.join(README), homepage)?;
        let personal = [
            "personal/profile.typ",
            "personal/photo.jpg",
            "resume.png",
            "resume.pdf",
            "template.pdf",
            "theme/local.typ",
        ];
        for path in personal {
            fs::write(src.join(path), "unlisted")?;
            fs::write(dst.join(path), "keep")?;
        }
        commit(&src)?;

        let update = |list: &str, check| {
            fs::create_dir(&repo)?;
            let result = sync(&dst, &repo, src.to_str().unwrap(), list, check);
            fs::remove_dir_all(&repo)?;
            result
        };
        update(old, true)?;
        assert!(!dst.join("theme/new.typ").exists());
        assert_eq!(fs::read_to_string(dst.join(README))?, homepage);
        fs::write(dst.join("theme/new.typ"), "local")?;
        assert!(update(old, false).is_err());
        assert_eq!(fs::read_to_string(dst.join("theme/new.typ"))?, "local");
        fs::remove_file(dst.join("theme/new.typ"))?;
        fs::write(dst.join("theme/old.typ"), "edited")?;
        assert!(update(old, false).is_err());
        assert_eq!(fs::read_to_string(dst.join(README))?, homepage);
        fs::write(dst.join("theme/old.typ"), "old")?;

        update(old, false)?;
        update(&new, false)?;
        assert!(!dst.join("theme/old.typ").exists());
        assert_eq!(fs::read_to_string(dst.join("theme/new.typ"))?, "new");
        assert_eq!(fs::read_to_string(dst.join(README))?, homepage);
        assert_eq!(fs::read(dst.join(PREVIEW))?, [0, 2]);
        for path in personal {
            assert_eq!(fs::read_to_string(dst.join(path))?, "keep");
        }
        fs::remove_dir_all(tmp)
    }
}
