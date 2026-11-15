use super::*;
use fs2::FileExt;
use std::{
    fs::{File, OpenOptions},
    thread,
};
pub struct Lock(File);
impl Lock {
    /// Holds the probe lock until recovery finishes. Lock files are never removed.
    pub fn owner(root: &Path, owner: &str) -> Result<Option<Self>> {
        if owner.len() != 32 || !owner.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(Error::new(
                "invalid_arguments",
                "Invalid history owner identity",
            ));
        }
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(root.join(format!("history-owner-{owner}.lock")))?;
        match file.try_lock_exclusive() {
            Ok(()) => Ok(Some(Self(file))),
            Err(e)
                if e.kind() == std::io::ErrorKind::WouldBlock
                    || e.raw_os_error() == fs2::lock_contended_error().raw_os_error() =>
            {
                Ok(None)
            }
            Err(e) => Err(e.into()),
        }
    }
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
            #[cfg(test)]
            if name == "lifecycle.lock" {
                test_wait::notify(root);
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

#[cfg(test)]
pub(crate) mod test_wait {
    use super::*;
    use std::sync::{Mutex, OnceLock, mpsc};
    static WAITERS: OnceLock<Mutex<std::collections::HashMap<PathBuf, mpsc::Sender<()>>>> =
        OnceLock::new();
    pub fn observe(root: &Path) -> mpsc::Receiver<()> {
        let (tx, rx) = mpsc::channel();
        assert!(
            WAITERS
                .get_or_init(Default::default)
                .lock()
                .unwrap()
                .insert(root.to_owned(), tx)
                .is_none()
        );
        rx
    }
    pub fn notify(root: &Path) {
        if let Some(tx) = WAITERS
            .get_or_init(Default::default)
            .lock()
            .unwrap()
            .remove(root)
        {
            let _ = tx.send(());
        }
    }
}
