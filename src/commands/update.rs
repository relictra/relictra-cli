use std::io;
use std::process::Command;
use crate::directory;

pub fn update() -> io::Result<()> {
    let dir = directory::ensure_app_dir()?;
    let status = Command::new("git")
        .arg("pull")
        .current_dir(dir.join("architecture"))
        .status()?;

    if !status.success() {
        return Err(io::Error::new(
            io::ErrorKind::Other,
            format!("git finished with the code {:?}", status.code()),
        ));
    }
    
    Ok(())
}