//! Lets an assistant use Obriva through the Model Context Protocol, over the
//! standard input and output of `obriva --mcp`. Nothing here uses the network.

mod access;
pub mod channel;
mod leave;
mod offline;
mod route;
#[cfg(test)]
mod tests;
mod tools;

use std::io::Write;
use std::path::Path;
use std::time::Duration;

use futures::FutureExt;
use futures::channel::oneshot;
use futures::future::{Either, select};
use rmcp::ServiceExt;
use rmcp::transport::IntoTransport;
use rmcp::transport::stdio;

pub use access::is_allowed_by;
pub use leave::stop_servers;

/// Time for a change that is being saved when the assistant disconnects. A
/// read of the standard input cannot be interrupted, so this needs a limit.
const SHUTDOWN_PATIENCE: Duration = Duration::from_secs(10);
/// When leaving, the change in progress has already finished.
const LEAVE_PATIENCE: Duration = Duration::from_millis(200);

/// What the user pastes in the settings of an assistant to start the server
/// of `executable`. `None` if that path cannot be written as JSON.
pub fn client_config(executable: &Path) -> Option<String> {
    // Written by hand so that the command comes before its arguments.
    let command = serde_json::to_string(executable.to_str()?).ok()?;
    Some(format!(
        "{{\n  \"mcpServers\": {{\n    \"obriva\": {{\n      \"command\": {command},\n      \"args\": [\"--mcp\"]\n    }}\n  }}\n}}"
    ))
}

/// Serves until the assistant closes the standard input or Obriva is about to
/// be uninstalled. Returns the exit code of the process.
pub fn run() -> i32 {
    match serve() {
        Ok(()) => 0,
        Err(error) => {
            // `eprintln!` panics when nobody reads the other end.
            let _ = writeln!(std::io::stderr(), "obriva --mcp: {error}");
            1
        }
    }
}

fn serve() -> Result<(), Box<dyn std::error::Error>> {
    let leave = leave::listen();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let server = tools::ObrivaServer::new(taskflow_store::data_root());
    let served = runtime.block_on(serve_until(server, stdio(), leave));
    let patience = match served {
        Ok(true) => LEAVE_PATIENCE,
        _ => SHUTDOWN_PATIENCE,
    };
    runtime.shutdown_timeout(patience);
    served.map(|_| ())
}

/// Returns true if it ended because `leave` asked for it, after the call in
/// progress.
async fn serve_until<T, E, A>(
    server: tools::ObrivaServer,
    transport: T,
    leave: oneshot::Receiver<()>,
) -> Result<bool, Box<dyn std::error::Error>>
where
    T: IntoTransport<rmcp::RoleServer, E, A>,
    E: std::error::Error + Send + Sync + 'static,
{
    let turns = server.turns();
    // Covers the wait for the first message too.
    let session = async move {
        let server = server.serve(transport).await?;
        server.waiting().await?;
        Ok::<_, Box<dyn std::error::Error>>(())
    };
    let asked = async move {
        if leave.await.is_err() {
            std::future::pending::<()>().await;
        }
    };
    match select(session.boxed_local(), asked.boxed_local()).await {
        Either::Left((ended, _)) => ended.map(|()| false),
        Either::Right(((), session)) => {
            // The session goes on meanwhile, so the answer can still go out.
            let closed = tokio::task::spawn_blocking(move || turns.close());
            if let Either::Right((_, closed)) = select(closed, session).await {
                closed.await?;
            }
            Ok(true)
        }
    }
}
