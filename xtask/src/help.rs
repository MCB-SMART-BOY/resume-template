//! 从同一份命令说明生成总览与子命令帮助。

struct Topic {
    usage: &'static str,
    brief: &'static str,
    detail: &'static str,
}

const GROUPS: &[(&str, &[Topic])] = &[
    (
        "开始编辑",
        &[
            Topic {
                usage: "init [--full]",
                brief: "创建 personal/，保留已有资料",
                detail: "默认生成精简起稿。使用 --full 复制全部示例。\n先修改 personal/profile.typ，再运行 cargo xtask watch。",
            },
            Topic {
                usage: "watch [file.typ]",
                brief: "保存时自动更新 PDF",
                detail: "直接运行 cargo xtask watch，另行打开 resume.pdf。按 Ctrl+C 停止。\n首次添加或移除 personal/photo.jpg 后请重启监听。",
            },
            Topic {
                usage: "doctor",
                brief: "检查工具、字体和个人资料",
                detail: "只检查当前环境，不下载或安装 Typst，不写入简历。\n首次编译可自动安装 Typst。Git 用于模板更新和工程测试。",
            },
        ],
    ),
    (
        "导出简历",
        &[
            Topic {
                usage: "review",
                brief: "试排个人简历，定位可能残留的示例",
                detail: "只读检查已安装的 Typst 和 personal/，列出疑似示例的文件和行号。\n请人工核实命中项。检查不会替你判断经历真伪或生成成品。",
            },
            Topic {
                usage: "build [file.typ]",
                brief: "导出 PDF，省略命令时默认执行",
                detail: "优先编译 personal/ 到 resume.pdf。没有个人目录时导出 template.pdf。\n显式指定 template.typ 会编译公开示例。资料文件无需单独编译。",
            },
            Topic {
                usage: "png [file.typ]",
                brief: "导出首页 PNG",
                detail: "个人预览保存到 resume.png，公开预览保存到 assets/resume-preview.png。\n多页简历只导出第一页，分辨率为 192 ppi。",
            },
            Topic {
                usage: "release",
                brief: "检查并生成个人 PDF 和 PNG",
                detail: "编译或排版检查失败时保留已有成品。个人导出无需运行 Rust 工程测试。\n没有 personal/ 时执行完整检查并生成公开示例和 ZIP。不会上传文件。",
            },
        ],
    ),
    (
        "同步模板",
        &[
            Topic {
                usage: "update [--check]",
                brief: "从 GitHub 同步模板，保留个人资料",
                detail: "先用 cargo xtask update --check 查看变化，再运行 cargo xtask update。\n保留 personal/、README.md、resume.pdf 和 resume.png。不会提交或推送。\n智能体文件独立管理，需同步时另用 cargo xtask agents。",
            },
            Topic {
                usage: "agents [--check]",
                brief: "检查或安装项目内的智能体技能",
                detail: "使用 --check 离线核对公开版指纹。安装时从上游读取已登记的技能。\n发现自定义文件时停止，不会覆盖。此操作不会修改全局配置。",
            },
        ],
    ),
    (
        "维护模板",
        &[
            Topic {
                usage: "check",
                brief: "检查 Rust、运行测试并试排当前简历",
                detail: "需要 Git、rustfmt 和 Clippy。试排只在内存中进行，保留现有文档。",
            },
            Topic {
                usage: "test",
                brief: "运行工作区测试和排版断言",
                detail: "需要 Git 和 Typst。更新测试仅使用临时的本地 Git 仓库。",
            },
            Topic {
                usage: "package",
                brief: "仅打包公开模板与示例",
                detail: "输出 target/dist/resume-template-typst.zip。只收录公开清单、授权、示例与使用说明。",
            },
            Topic {
                usage: "tools",
                brief: "显示 Typst 版本，缺失时自动安装",
                detail: "优先使用 TYPST、.tools/bin/typst、系统 Typst。仅检查环境可用 cargo xtask doctor。",
            },
        ],
    ),
];

fn lookup(task: &str) -> Option<&'static Topic> {
    GROUPS
        .iter()
        .flat_map(|(_, topics)| *topics)
        .find(|t| t.usage.split_whitespace().next() == Some(task))
}

pub fn show(task: Option<&str>) -> std::io::Result<()> {
    if let Some(name) = task.filter(|s| !matches!(*s, "help" | "--help" | "-h")) {
        let topic = lookup(name).ok_or_else(|| invalid(name))?;
        println!(
            "cargo xtask {}\n\n{}\n{}",
            topic.usage, topic.brief, topic.detail
        );
        return Ok(());
    }
    println!("Typst 中文简历\n\n首次使用请运行 cargo xtask init，然后运行 cargo xtask watch。");
    for (group, topics) in GROUPS {
        println!("\n{group}");
        for topic in *topics {
            println!("  cargo xtask {:<21} {}", topic.usage, topic.brief);
        }
    }
    println!("\n查看单条命令的用法，例如 cargo xtask init --help。");
    Ok(())
}

pub fn invalid(task: &str) -> std::io::Error {
    match lookup(task) {
        Some(topic) => {
            std::io::Error::other(format!("参数有误，请使用 cargo xtask {}。", topic.usage))
        }
        None => std::io::Error::other(format!(
            "未找到命令 {task}。运行 cargo xtask help 查看所有命令。"
        )),
    }
}
