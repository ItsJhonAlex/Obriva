//! Keeps a second Obriva from writing to the same data folder.
//!
//! Every save rewrites the whole database from memory, so two processes would
//! silently discard each other's changes.

use std::fs::{self, File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};

const LOCK_FILE: &str = "obriva.lock";

/// Held while this process owns the data folder. The system releases the lock
/// when the process ends, even after a crash.
#[derive(Debug)]
pub struct InstanceLock {
    _file: File,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstanceLockError {
    /// Another process holds the lock.
    AlreadyRunning,
    /// The lock file could not be created or locked.
    Io,
}

pub fn instance_lock_path(root: &Path) -> PathBuf {
    root.join("Obriva").join(LOCK_FILE)
}

/// Takes the lock without waiting. Call it before `resolve_db_path`, which may
/// copy the legacy database.
pub fn acquire_instance_lock(root: &Path) -> Result<InstanceLock, InstanceLockError> {
    let path = instance_lock_path(root);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|_| InstanceLockError::Io)?;
    }
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&path)
        .map_err(|_| InstanceLockError::Io)?;
    match file.try_lock() {
        Ok(()) => Ok(InstanceLock { _file: file }),
        Err(TryLockError::WouldBlock) => Err(InstanceLockError::AlreadyRunning),
        Err(TryLockError::Error(_)) => Err(InstanceLockError::Io),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_one_holder_at_a_time() {
        let root = std::env::temp_dir().join(format!("obriva-lock-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);

        let first = acquire_instance_lock(&root).expect("the first instance takes the lock");
        assert_eq!(
            acquire_instance_lock(&root).unwrap_err(),
            InstanceLockError::AlreadyRunning
        );

        drop(first);
        acquire_instance_lock(&root).expect("the lock is free once the first instance ends");

        let _ = fs::remove_dir_all(&root);
    }
}
