use std::process::{Command, Output};

fn xtask(args: &[&str]) -> Output {
    // 帮助与参数校验必须在寻找编译器、联网或改动工作区之前完成。
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(args)
        .env("TYPST", ".missing-test-compiler/typst")
        .env("GIT_ALLOW_PROTOCOL", "")
        .output()
        .unwrap()
}

#[test]
fn help_is_available_before_installing_typst() {
    let overview = String::from_utf8(xtask(&["--help"]).stdout).unwrap();
    for task in [
        "init", "watch", "build", "png", "release", "update", "doctor", "tools", "package",
        "check", "test", "review", "agents",
    ] {
        let prefix = format!("cargo xtask {task}");
        assert!(overview.contains(&prefix), "{task}");
        let detail = xtask(&[task, "--help"]);
        assert!(detail.status.success(), "{task}");
        assert!(detail.stdout.starts_with(prefix.as_bytes()), "{task}");
        for args in [[task, "-h"], ["help", task]] {
            let other = xtask(&args);
            assert!(other.status.success(), "{args:?}");
            assert_eq!(detail.stdout, other.stdout, "{args:?}");
        }
    }
}

#[test]
fn invalid_flags_are_not_treated_as_source_names() {
    for args in [
        ["watch", "--typo"],
        ["init", "--typo"],
        ["agents", "--force"],
        ["review", "--typo"],
        ["update", "--typo"],
    ] {
        let result = xtask(&args);
        assert!(!result.status.success());
        let message = String::from_utf8(result.stderr).unwrap();
        assert!(message.contains(&format!("cargo xtask {}", args[0])));
        assert!(!message.contains("--typo.typ"));
    }
}

#[test]
fn doctor_points_to_the_configured_but_missing_compiler() {
    let result = xtask(&["doctor"]);
    assert!(!result.status.success());
    let message = String::from_utf8(result.stderr).unwrap();
    assert!(message.contains(".missing-test-compiler"));
    assert!(message.contains("TYPST"));
}
