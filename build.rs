use std::{env, fs, io, path::PathBuf};

fn main() -> io::Result<()> {
    let name = env!("CARGO_PKG_NAME");
    let version = env!("CARGO_PKG_VERSION");
    let package = PathBuf::from(env::var_os("OUT_DIR").unwrap())
        .join("local")
        .join(name)
        .join(version);

    // Typst 的本地包只包含入口和主题。字体直接从 Cargo 依赖目录加载。
    fs::create_dir_all(package.join("theme"))?;
    for file in [
        "resume.typ",
        "theme/styles.typ",
        "theme/components.typ",
        "theme/header.typ",
        "theme/document.typ",
    ] {
        println!("cargo::rerun-if-changed={file}");
        fs::copy(file, package.join(file))?;
    }
    fs::write(
        package.join("typst.toml"),
        format!(
            "[package]\nname = \"{name}\"\nversion = \"{version}\"\nentrypoint = \"resume.typ\"\n"
        ),
    )
}
