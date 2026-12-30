//! Decides how an operation reaches the data.

use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::Value;
use taskflow_ops::{ErrorCode, OpError, Operation};

use crate::{access, offline};

const RETRY_DELAY: Duration = Duration::from_millis(100);

/// While Obriva starts or closes it holds the data for a moment, so a busy
/// answer is only final after `patience`.
pub(crate) fn call(
    root: &Path,
    operation: &Operation,
    patience: Duration,
) -> Result<Value, OpError> {
    let started = Instant::now();
    loop {
        // Checked every time: the user can turn it off during the wait.
        if !access::is_allowed(root) {
            return Err(OpError::new(
                ErrorCode::AccessOff,
                "Obriva does not allow assistants yet. Ask the user to turn it on in the \
                 Settings of Obriva.",
            ));
        }
        match offline::execute(root, operation) {
            Err(error) if error.code == ErrorCode::AppBusy && started.elapsed() < patience => {
                std::thread::sleep(RETRY_DELAY);
            }
            result => return result,
        }
    }
}
