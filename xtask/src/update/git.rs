//! Git 只负责下载、读取文件指纹和应用补丁。所有上游对象留在临时仓库。
use resume_bundle::manifest::regular_file;
use std::{
    collections::{BTreeMap, BTreeSet},
    io,
    path::Path,
    process::Command,
};

pub(super) fn run(dir: &Path, args: &[&str]) -> io::Result<String> {
    let output = Command::new("git")
        .current_dir(dir)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env("GIT_TERMINAL_PROMPT", "0")
        // 与用户全局配置隔离。旧 ZIP 在 Windows 更新后可能含有 CRLF，
        // 比较时按 Git 的文本规则读入，应用补丁时统一写 LF。
        .args(["-c", "core.autocrlf=input"])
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

pub(super) type Tree = BTreeMap<String, String>;

pub(super) fn tree(repo: &Path, rev: &str) -> io::Result<Tree> {
    let mut files = Tree::new();
    for line in run(repo, &["ls-tree", "-r", rev])?.lines() {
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

pub(super) fn local_tree(root: &Path, paths: &BTreeSet<&str>) -> io::Result<Tree> {
    for file in paths {
        if !regular_file(root, file)? {
            return Err(io::Error::other(format!(
                "本地模板文件缺失 {file}，已停止更新"
            )));
        }
    }
    let mut args = vec!["hash-object", "--"];
    args.extend(paths);
    let ids = run(root, &args)?;
    if ids.lines().count() != paths.len() {
        return Err(io::Error::other("无法核对完整的本地模板"));
    }
    Ok(paths
        .iter()
        .zip(ids.lines())
        .map(|(&name, id)| (name.to_owned(), id.to_owned()))
        .collect())
}

pub(super) fn fetch(repo: &Path, url: &str) -> io::Result<String> {
    run(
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
    Ok(run(repo, &["rev-parse", "HEAD"])?.trim().to_owned())
}

// Git 先校验整份补丁再应用。只允许清单中的精确路径，不触碰个人仓库的暂存区。
pub(super) fn apply(
    root: &Path,
    repo: &Path,
    base: &str,
    changes: &[&str],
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
    run(repo, &diff)?;
    let paths = local.keys().map(String::as_str).collect();
    if local_tree(root, &paths)? != *local {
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
    run(root, &args)?;
    Ok(())
}
