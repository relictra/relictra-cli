use std::{io, path};
use std::process::Command;

mod directory;

pub fn install() -> io::Result<()>{
    let dir = directory::ensure_app_dir()?;
    
    let status = Command::new("git")
        .arg("clone")
        .arg("https://github.com/fr1ckss/relictra-architecture.git")
        .arg(path::PathBuf::from(&dir).join("architecture"))
        .status()?;

    if !status.success() {
        return Err(io::Error::new(
            io::ErrorKind::Other,
            format!("git finished with the code {:?}", status.code()),
        ));
    }

    Ok(())
}