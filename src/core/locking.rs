use super::*;
use fs2::FileExt;
use std::{
    fs::{File, OpenOptions},
    thread,
};
pub struct Lock(File);
impl Lock {
    pub fn acquire(root: &Path, name: &str, exclusive: bool, control: &Control) -> Result<Self> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(root.join(name))?;
        let until = Instant::now() + Duration::from_secs(5);
        loop {
            control.check().map_err(|mut error| {
                error.message = format!("{} while waiting for {} at {}; close active readers and wait for import, regeneration, backup or maintenance to finish, then retry", error.message, name, root.display());
                error
            })?;
            let result = if exclusive {
                file.try_lock_exclusive()
            } else {
                FileExt::try_lock_shared(&file)
            };
            match result {
                Ok(()) => return Ok(Self(file)),
                Err(e)
                    if e.kind() == std::io::ErrorKind::WouldBlock
                        || e.raw_os_error() == fs2::lock_contended_error().raw_os_error() => {}
                Err(e) => return Err(e.into()),
            }
            if Instant::now() >= until {
                return Err(Error::new(
                    "busy",
                    format!(
                        "Library {} lock at {} is busy; close active readers and wait for import, regeneration, backup or maintenance to finish, then retry",
                        name,
                        root.display()
                    ),
                ));
            }
            thread::sleep(Duration::from_millis(20));
        }
    }
}
impl Drop for Lock {
    fn drop(&mut self) {
        let _ = FileExt::unlock(&self.0);
    }
}
