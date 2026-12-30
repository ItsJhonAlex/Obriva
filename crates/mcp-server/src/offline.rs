//! Works on the database while Obriva is closed.

use std::path::Path;

use serde_json::{Value, json};
use taskflow_core::today_iso;
use taskflow_ops::{ErrorCode, OpError, Operation, Outcome};
use taskflow_store::{
    InstanceLockError, LoadError, SaveError, acquire_instance_lock, load, local_timestamp,
    resolve_db_path, save, write_pre_delete_backup,
};

/// Every save rewrites the whole database, so the instance lock is held from
/// before the read until after the write. Queries take it too: opening an old
/// database migrates it.
pub(crate) fn execute(root: &Path, operation: &Operation) -> Result<Value, OpError> {
    let _lock = acquire_instance_lock(root).map_err(|error| match error {
        InstanceLockError::AlreadyRunning => OpError::new(
            ErrorCode::AppBusy,
            "Obriva is open and its data cannot be used from here. Ask the user to quit it, \
             also from the tray, and try again.",
        ),
        InstanceLockError::Io => OpError::new(
            ErrorCode::DataUnavailable,
            "The data folder of Obriva could not be locked, so nothing was read or changed.",
        ),
    })?;
    let db_path = resolve_db_path(root);
    let loaded = load(&db_path).map_err(load_error)?;

    match taskflow_ops::execute(&loaded.workspace, operation, &today_iso())? {
        Outcome::Answer(mut answer) => {
            if matches!(operation, Operation::DeleteSpace(_)) && loaded.unreadable_citas > 0 {
                answer["unreadable_appointments"] = json!({
                    "count_in_all_spaces": loaded.unreadable_citas,
                    "message": "Obriva cannot read these appointments, so they are not listed \
                                here and the backup will not include them. Those of this space \
                                would be lost too. Tell the user.",
                });
            }
            Ok(answer)
        }
        Outcome::Changed { workspace, result } => {
            if operation.deletes() {
                let data_dir = db_path.parent().unwrap_or_else(|| Path::new("."));
                write_pre_delete_backup(data_dir, &loaded.workspace, &local_timestamp()).map_err(
                    |_| {
                        OpError::new(
                            ErrorCode::BackupFailed,
                            "Nothing was deleted, because the backup that Obriva makes first \
                             failed. Ask the user to check the disk and the backups folder.",
                        )
                    },
                )?;
            }
            save(&db_path, &workspace, &loaded.prefs).map_err(save_error)?;
            Ok(result)
        }
    }
}

fn load_error(error: LoadError) -> OpError {
    let message = match error {
        LoadError::Corrupt => {
            "The Obriva database could not be read. Nothing was changed. Ask the user to open \
             Obriva, where a backup can be restored from Settings."
        }
        LoadError::NewerSchema => {
            "A newer version of Obriva wrote this database, so nothing was read or changed. Ask \
             the user to update the Obriva that the assistant runs."
        }
        LoadError::MigrationBackup => {
            "The database needs an update and the copy that comes first failed. Nothing was \
             changed. Ask the user to check the disk and the backups folder."
        }
    };
    OpError::new(ErrorCode::DataUnavailable, message)
}

fn save_error(error: SaveError) -> OpError {
    let message = match error {
        SaveError::Io | SaveError::Database => {
            "The change could not be saved, so everything is as it was. Ask the user to check \
             the disk and try again."
        }
        SaveError::NewerSchema => {
            "A newer version of Obriva wrote this database, so nothing was changed. Ask the \
             user to update the Obriva that the assistant runs."
        }
    };
    OpError::new(ErrorCode::SaveFailed, message)
}
