pub(crate) mod agents;
mod git;

use crate::root;
use git::Tree;
use resume_bundle::manifest::{FILES, MANIFEST, PREVIEW, regular_file, sources};
use std::{collections::BTreeSet, env, fs, io, path::Path};

const UPSTREAM: &str = "https://github.com/MCB-SMART-BOY/resume-template.git";

pub fn run(check: bool) -> io::Result<()> {
    with_repo(|repo| sync(root(), repo, UPSTREAM, FILES, check))
}

fn with_repo(action: impl FnOnce(&Path) -> io::Result<()>) -> io::Result<()> {
    let repo = env::temp_dir().join(format!("resume-template-update-{}", std::process::id()));
    fs::create_dir(&repo)?;
    // 只在临时仓库中接收上游对象，不给个人仓库添加远端、分支或提交。
    let result = action(&repo);
    let cleanup = fs::remove_dir_all(repo);
    result.and(cleanup)
}

// 先比较最新源码，只有版本落后或有本地变更时才查历史。
// 连续的预览图提交可共用一份源码。优先取预览也吻合的版本，
// 找不到时以最近的源码版本为准，保留本地预览或本地的删除。
fn baseline(repo: &Path, local: &Tree, head: &str, latest: &Tree) -> io::Result<(String, Tree)> {
    let differences = |upstream: &Tree| {
        local
            .iter()
            .filter(|(path, oid)| path.as_str() != PREVIEW && upstream.get(*path) != Some(*oid))
            .map(|(path, _)| path.as_str())
            .collect::<Vec<_>>()
    };
    let mut closest = differences(latest);
    let mut candidate = None;
    if closest.is_empty() {
        if local.get(PREVIEW) == latest.get(PREVIEW) {
            return Ok((head.to_owned(), latest.clone()));
        }
        candidate = Some((head.to_owned(), latest.clone()));
    }
    for rev in git::run(repo, &["rev-list", "--first-parent", "--skip=1", "HEAD"])?.lines() {
        let upstream = git::tree(repo, rev)?;
        if !upstream.contains_key(MANIFEST) {
            break;
        }
        let different = differences(&upstream);
        if different.is_empty() {
            if local.get(PREVIEW) == upstream.get(PREVIEW) {
                return Ok((rev.to_owned(), upstream));
            }
            candidate.get_or_insert((rev.to_owned(), upstream));
        } else if candidate.is_some() {
            break;
        } else if different.len() < closest.len() {
            closest = different;
        }
    }
    candidate.ok_or_else(|| {
        io::Error::other(format!(
            "本地模板与上游版本不一致，未写入任何文件。请先保留并处理这些修改：{}",
            closest.join("、")
        ))
    })
}

fn sync(root: &Path, repo: &Path, url: &str, list: &str, check: bool) -> io::Result<()> {
    let mut current = sources(list)?;
    if regular_file(root, PREVIEW)? {
        current.insert(PREVIEW);
    }
    let local = git::local_tree(root, &current)?;
    let head = git::fetch(repo, url)?;
    let latest = git::tree(repo, &head)?;
    let (base, previous) = baseline(repo, &local, &head, &latest)?;
    let keep_preview = local.get(PREVIEW) != previous.get(PREVIEW);
    if keep_preview && local.get(PREVIEW) != latest.get(PREVIEW) {
        println!("保留本地预览图状态 {PREVIEW}。");
    }
    if head == base {
        println!("模板已是最新版本 main@{}。", &base[..10]);
        return Ok(());
    }

    let manifest = if latest.get(MANIFEST) == local.get(MANIFEST) {
        list.to_owned()
    } else {
        git::run(repo, &["show", &format!("HEAD:{MANIFEST}")])?
    };
    let mut incoming = sources(&manifest)?;
    incoming.insert(PREVIEW);
    let changes = plan(root, &local, &previous, &latest, &incoming)?;
    for &file in &changes {
        let action = if !local.contains_key(file) {
            "新增"
        } else if !incoming.contains(file) {
            "删除"
        } else {
            "修改"
        };
        println!("{action}  {file}");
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

    git::apply(root, repo, &base, &changes, &local)?;
    println!("模板已更新。运行 cargo xtask release 检查并生成 PDF。");
    Ok(())
}

// 在报告或应用任何更改前，核对清单增删和本地同名文件。
fn plan<'a>(
    root: &Path,
    local: &'a Tree,
    previous: &Tree,
    latest: &Tree,
    incoming: &BTreeSet<&'a str>,
) -> io::Result<Vec<&'a str>> {
    let mut changes = Vec::new();
    let current: BTreeSet<_> = local.keys().map(String::as_str).collect();
    for &file in current.union(incoming) {
        if file == PREVIEW && local.get(PREVIEW) != previous.get(PREVIEW) {
            continue;
        }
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
        changes.push(file);
    }
    Ok(changes)
}

#[cfg(test)]
mod tests;
