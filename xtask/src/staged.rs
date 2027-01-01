//! 写入同目录临时文件，内容准备完毕再替换目标。失败时清理未安装的临时文件。
use std::{fs, io, path::PathBuf};

pub(crate) struct Staged {
    pub(crate) target: PathBuf,
    temp: Option<PathBuf>,
}

impl Staged {
    pub(crate) fn new(target: PathBuf) -> io::Result<Self> {
        match target.symlink_metadata() {
            Ok(info) if !info.is_file() => {
                return Err(io::Error::other(format!(
                    "输出路径不是普通文件 {}",
                    target.display()
                )));
            }
            Ok(_) => {}
            Err(err) if err.kind() == io::ErrorKind::NotFound => {}
            Err(err) => return Err(err),
        }
        Ok(Self { target, temp: None })
    }

    pub(crate) fn write(
        &mut self,
        write: impl FnOnce(&mut fs::File) -> io::Result<()>,
    ) -> io::Result<()> {
        let temp = self
            .target
            .with_added_extension(format!("{}.tmp", std::process::id()));
        let mut file = fs::File::create_new(&temp)?;
        self.temp = Some(temp);
        write(&mut file)?;
        file.sync_all()
    }

    pub(crate) fn install(mut self) -> io::Result<()> {
        if let Some(temp) = &self.temp {
            fs::rename(temp, &self.target)?;
            self.temp = None;
        }
        println!("{}", self.target.display());
        Ok(())
    }
}

impl Drop for Staged {
    fn drop(&mut self) {
        if let Some(temp) = &self.temp {
            let _ = fs::remove_file(temp);
        }
    }
}
