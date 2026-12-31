//! Local channel between the MCP server and the open app. Each connection
//! carries one request and one answer, both as a length followed by JSON.
//!
//! Only Windows has it. Elsewhere [`request`] never finds the app and [`serve`]
//! ends at once.

use std::fmt;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use futures::Stream;
use futures::channel::oneshot;
use serde_json::Value;
use taskflow_ops::{OpError, Operation};

#[cfg(windows)]
mod pipe;
#[cfg(any(windows, test))]
mod wire;

pub type Answer = Result<Value, OpError>;

/// A request that reached the app.
#[derive(Debug, Clone)]
pub struct Incoming {
    pub operation: Operation,
    pub reply: Reply,
}

/// Where the answer to an [`Incoming`] goes. Only the first answer counts. If
/// every copy is dropped without one, the connection is closed.
#[derive(Clone)]
pub struct Reply(Arc<Mutex<Option<oneshot::Sender<Answer>>>>);

impl fmt::Debug for Reply {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Reply")
            .field("waiting", &self.is_waiting())
            .finish()
    }
}

impl Incoming {
    /// A request and where its answer will arrive, without a connection.
    pub fn new(operation: Operation) -> (Self, oneshot::Receiver<Answer>) {
        let (sender, receiver) = oneshot::channel();
        let reply = Reply(Arc::new(Mutex::new(Some(sender))));
        (Self { operation, reply }, receiver)
    }
}

impl Reply {
    /// False once answered, or when whoever asked gave up. Check it before
    /// changing anything.
    pub fn is_waiting(&self) -> bool {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .is_some_and(|sender| !sender.is_canceled())
    }

    pub fn send(&self, answer: Answer) {
        let sender = self.0.lock().unwrap_or_else(PoisonError::into_inner).take();
        if let Some(sender) = sender {
            let _ = sender.send(answer);
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ChannelError {
    /// No app took the request, so nothing happened.
    Unavailable,
    /// The request was refused, or the app answered with an error.
    #[cfg_attr(not(any(windows, test)), allow(dead_code))]
    Refused(OpError),
    /// The request was sent and no answer came back.
    #[cfg_attr(not(any(windows, test)), allow(dead_code))]
    Lost,
}

/// Requests of assistants for the app that owns the data in `root`. The
/// channel exists while the stream is polled and closes when it is dropped.
/// It needs a tokio runtime.
#[cfg(windows)]
pub fn serve(root: &Path) -> impl Stream<Item = Incoming> + Send + 'static + use<> {
    pipe::serve(root)
}

#[cfg(not(windows))]
pub fn serve(_root: &Path) -> impl Stream<Item = Incoming> + Send + 'static + use<> {
    futures::stream::empty()
}

/// Sends `operation` to the open app and waits for the answer. It blocks, so
/// it must not run in an async task.
#[cfg(windows)]
pub(crate) fn request(root: &Path, operation: &Operation) -> Result<Value, ChannelError> {
    let exchange = pipe::request(root, operation);
    match tokio::runtime::Handle::try_current() {
        Ok(handle) => handle.block_on(exchange),
        Err(_) => tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|_| ChannelError::Unavailable)?
            .block_on(exchange),
    }
}

#[cfg(not(windows))]
pub(crate) fn request(_root: &Path, _operation: &Operation) -> Result<Value, ChannelError> {
    Err(ChannelError::Unavailable)
}
