//! Decides how an operation reaches the data: through the open app, or
//! straight to the database when Obriva is closed.

use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::Value;
use taskflow_ops::{ErrorCode, OpError, Operation};

use crate::channel::{self, ChannelError};
use crate::{access, offline};

const RETRY_DELAY: Duration = Duration::from_millis(100);

/// While Obriva starts or closes it holds the data without answering, so that
/// is only final after `patience`.
pub(crate) fn call(
    root: &Path,
    operation: &Operation,
    patience: Duration,
) -> Result<Value, OpError> {
    let started = Instant::now();
    loop {
        // Checked every time: the user can turn it off during the wait.
        if !access::is_allowed(root) {
            return Err(OpError::access_off());
        }
        let busy = match channel::request(root, operation) {
            Ok(value) => return Ok(value),
            Err(ChannelError::Refused(error)) => return Err(error),
            Err(ChannelError::Lost) if !operation.reads() => {
                return Err(OpError::new(
                    ErrorCode::OutcomeUnknown,
                    "The connection with Obriva was lost after sending this change, so it may \
                     or may not have been applied. Check the current data before trying again.",
                ));
            }
            Err(ChannelError::Lost) => OpError::new(
                ErrorCode::AppBusy,
                "Obriva is open but did not answer. Try again in a moment.",
            ),
            Err(ChannelError::Unavailable) => match offline::execute(root, operation) {
                Err(error) if error.code == ErrorCode::AppBusy => error,
                result => return result,
            },
        };
        if started.elapsed() >= patience {
            return Err(busy);
        }
        std::thread::sleep(RETRY_DELAY);
    }
}
