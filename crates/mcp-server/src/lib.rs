//! Lets an assistant use Obriva through the Model Context Protocol, over the
//! standard input and output of `obriva --mcp`. Nothing here uses the network.

mod access;
pub mod channel;
mod offline;
mod route;
#[cfg(test)]
mod tests;
mod tools;

use std::io::Write;
use std::time::Duration;

use rmcp::ServiceExt;
use rmcp::transport::stdio;

pub use access::is_allowed_by;

/// Time for a change that is being saved when the assistant disconnects. A
/// read of the standard input cannot be interrupted, so this needs a limit.
const SHUTDOWN_PATIENCE: Duration = Duration::from_secs(10);

/// Serves until the assistant closes the standard input. Returns the exit code
/// of the process.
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
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let served = runtime.block_on(async {
        let server = tools::ObrivaServer::new(taskflow_store::data_root());
        server.serve(stdio()).await?.waiting().await?;
        Ok(())
    });
    runtime.shutdown_timeout(SHUTDOWN_PATIENCE);
    served
}
