//! What travels through one connection.

use std::io;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use taskflow_ops::{ErrorCode, OpError, Operation};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::time::timeout;

use super::{Answer, ChannelError, Incoming};

/// Raise it when the other side could misunderstand a message.
const VERSION: u32 = 1;
const MAX_REQUEST: usize = 1024 * 1024;
/// A list of 500 tasks can be longer than any request. This is also what the
/// MCP transport accepts.
const MAX_ANSWER: usize = 16 * 1024 * 1024;

#[derive(Debug, Clone, Copy)]
pub(super) struct Patience {
    /// For the other side to send or take a message.
    pub transfer: Duration,
    /// For the app to answer.
    pub app: Duration,
}

#[cfg(windows)]
pub(super) const SERVER: Patience = Patience {
    transfer: Duration::from_secs(5),
    app: Duration::from_secs(20),
};
/// Longer than the server's, so that the app has given up first.
#[cfg(windows)]
pub(super) const CLIENT: Duration = Duration::from_secs(40);

#[derive(Serialize, Deserialize)]
struct Request<T> {
    version: u32,
    operation: T,
}

#[derive(Serialize, Deserialize)]
struct Response {
    version: u32,
    answer: Answer,
}

/// Read first: another version may have a different shape.
#[derive(Deserialize)]
struct Header {
    version: u32,
}

enum FrameError {
    TooLarge,
    Broken,
}

fn encode(message: &impl Serialize, max: usize) -> Option<Vec<u8>> {
    let body = serde_json::to_vec(message).ok()?;
    if body.len() > max {
        return None;
    }
    let length = u32::try_from(body.len()).ok()?;
    let mut frame = Vec::with_capacity(4 + body.len());
    frame.extend_from_slice(&length.to_le_bytes());
    frame.extend_from_slice(&body);
    Some(frame)
}

async fn read_frame(io: &mut (impl AsyncRead + Unpin), max: usize) -> Result<Vec<u8>, FrameError> {
    let length = io.read_u32_le().await.map_err(|_| FrameError::Broken)? as usize;
    if length > max {
        return Err(FrameError::TooLarge);
    }
    let mut body = vec![0; length];
    io.read_exact(&mut body)
        .await
        .map_err(|_| FrameError::Broken)?;
    Ok(body)
}

async fn write_frame(io: &mut (impl AsyncWrite + Unpin), frame: &[u8]) -> io::Result<()> {
    io.write_all(frame).await?;
    io.flush().await
}

fn check_version(body: &[u8]) -> Result<(), OpError> {
    let header: Header = serde_json::from_slice(body).map_err(unreadable)?;
    if header.version == VERSION {
        Ok(())
    } else {
        Err(mismatch())
    }
}

fn mismatch() -> OpError {
    OpError::new(
        ErrorCode::ProtocolMismatch,
        "The open Obriva and the one the assistant runs are different versions and cannot talk \
         to each other. Nothing was changed. Ask the user to update both, or to quit Obriva.",
    )
}

fn unreadable(error: serde_json::Error) -> OpError {
    OpError::new(
        ErrorCode::Invalid,
        format!("The open Obriva could not read this request: {error}. Nothing was changed."),
    )
}

fn too_large() -> OpError {
    OpError::new(
        ErrorCode::Invalid,
        "This request is larger than 1 MB. Nothing was changed. Send less text.",
    )
}

fn decode_request(body: &[u8]) -> Result<Operation, OpError> {
    check_version(body)?;
    serde_json::from_slice::<Request<Operation>>(body)
        .map(|request| request.operation)
        .map_err(unreadable)
}

fn decode_answer(body: &[u8]) -> Result<Value, ChannelError> {
    let header: Header = serde_json::from_slice(body).map_err(|_| ChannelError::Lost)?;
    if header.version != VERSION {
        return Err(ChannelError::Refused(mismatch()));
    }
    serde_json::from_slice::<Response>(body)
        .map_err(|_| ChannelError::Lost)?
        .answer
        .map_err(ChannelError::Refused)
}

/// Client side. The frame is encoded before connecting.
pub(super) fn encode_request(operation: &Operation) -> Result<Vec<u8>, ChannelError> {
    let request = Request {
        version: VERSION,
        operation,
    };
    encode(&request, MAX_REQUEST).ok_or(ChannelError::Refused(too_large()))
}

pub(super) async fn exchange(
    mut io: impl AsyncRead + AsyncWrite + Unpin,
    frame: &[u8],
    patience: Duration,
) -> Result<Value, ChannelError> {
    let talk = async {
        write_frame(&mut io, frame)
            .await
            .map_err(|_| ChannelError::Lost)?;
        let body = read_frame(&mut io, MAX_ANSWER)
            .await
            .map_err(|_| ChannelError::Lost)?;
        decode_answer(&body)
    };
    timeout(patience, talk)
        .await
        .unwrap_or(Err(ChannelError::Lost))
}

/// Server side. Whatever arrives, it only ends this connection.
pub(super) async fn attend(
    mut io: impl AsyncRead + AsyncWrite + Unpin,
    patience: Patience,
    deliver: impl FnOnce(Incoming) -> bool,
) {
    let answer = match timeout(patience.transfer, read_frame(&mut io, MAX_REQUEST)).await {
        Ok(Ok(body)) => match decode_request(&body) {
            Ok(operation) => {
                let (incoming, answered) = Incoming::new(operation);
                if !deliver(incoming) {
                    return;
                }
                // Dropping `answered` tells the app not to go ahead.
                match timeout(patience.app, answered).await {
                    Ok(Ok(answer)) => answer,
                    _ => return,
                }
            }
            Err(error) => Err(error),
        },
        Ok(Err(FrameError::TooLarge)) => Err(too_large()),
        Ok(Err(FrameError::Broken)) | Err(_) => return,
    };
    let response = Response {
        version: VERSION,
        answer,
    };
    // Without an answer the client reports that the outcome is unknown.
    let Some(frame) = encode(&response, MAX_ANSWER) else {
        return;
    };
    let finish = async {
        write_frame(&mut io, &frame).await?;
        // The client closes when it has read everything.
        let _ = io.read(&mut [0; 1]).await;
        io::Result::Ok(())
    };
    let _ = timeout(patience.transfer, finish).await;
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use taskflow_ops::CreateSpace;

    use super::*;

    const QUICK: Patience = Patience {
        transfer: Duration::from_secs(5),
        app: Duration::from_secs(5),
    };

    fn block_on<T>(future: impl Future<Output = T>) -> T {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(future)
    }

    fn frame(body: &[u8]) -> Vec<u8> {
        let mut frame = (body.len() as u32).to_le_bytes().to_vec();
        frame.extend_from_slice(body);
        frame
    }

    fn create() -> Operation {
        Operation::CreateSpace(CreateSpace {
            name: "Diseño".to_owned(),
            color: None,
            icon: None,
        })
    }

    async fn ask(answer: Answer) -> Result<Value, ChannelError> {
        let (client, server) = tokio::io::duplex(64);
        tokio::spawn(attend(server, QUICK, move |incoming| {
            assert_eq!(incoming.operation, create());
            incoming.reply.send(answer);
            true
        }));
        let frame = encode_request(&create()).unwrap();
        exchange(client, &frame, QUICK.app).await
    }

    /// Sends raw bytes that must not reach the app.
    async fn raw(bytes: &[u8]) -> Result<Value, ChannelError> {
        let (client, server) = tokio::io::duplex(4096);
        tokio::spawn(attend(server, QUICK, |_| panic!("must not be delivered")));
        exchange(client, bytes, QUICK.app).await
    }

    fn code(result: Result<Value, ChannelError>) -> ErrorCode {
        match result {
            Err(ChannelError::Refused(error)) => error.code,
            other => panic!("expected a refusal, got {other:?}"),
        }
    }

    #[test]
    fn requests_and_answers_make_the_round_trip() {
        block_on(async {
            let value = json!({ "name": "Diseño", "long": "x".repeat(5000) });
            assert_eq!(ask(Ok(value.clone())).await, Ok(value));
            assert_eq!(
                ask(Err(OpError::save_failed())).await,
                Err(ChannelError::Refused(OpError::save_failed()))
            );
        });
    }

    #[test]
    fn oversized_requests_are_refused_on_both_sides() {
        let huge = Operation::CreateSpace(CreateSpace {
            name: "x".repeat(MAX_REQUEST),
            color: None,
            icon: None,
        });
        assert_eq!(
            code(encode_request(&huge).map(|_| Value::Null)),
            ErrorCode::Invalid
        );
        let length = (MAX_REQUEST as u32 + 1).to_le_bytes();
        assert_eq!(code(block_on(raw(&length))), ErrorCode::Invalid);
    }

    #[test]
    fn invalid_requests_get_an_error() {
        for body in [
            "not json",
            r#"{"version": 1, "operation": {"tool": "format_disk"}}"#,
            r#"{"version": 1}"#,
        ] {
            assert_eq!(
                code(block_on(raw(&frame(body.as_bytes())))),
                ErrorCode::Invalid,
                "{body}"
            );
        }
    }

    #[test]
    fn another_version_is_reported_on_both_sides() {
        let future = frame(br#"{"version": 2, "something": "else"}"#);
        assert_eq!(code(block_on(raw(&future))), ErrorCode::ProtocolMismatch);
        assert_eq!(
            code(decode_answer(br#"{"version": 2, "other": true}"#)),
            ErrorCode::ProtocolMismatch
        );
    }

    #[test]
    fn a_missing_answer_is_a_lost_connection() {
        block_on(async {
            let (client, server) = tokio::io::duplex(4096);
            tokio::spawn(attend(server, QUICK, |incoming| {
                drop(incoming);
                true
            }));
            let frame = encode_request(&create()).unwrap();
            assert_eq!(
                exchange(client, &frame, QUICK.app).await,
                Err(ChannelError::Lost)
            );
        });
    }

    #[test]
    fn the_app_learns_that_nobody_waits_any_more() {
        block_on(async {
            let (client, server) = tokio::io::duplex(4096);
            let (keep, kept) = futures::channel::oneshot::channel();
            let impatient = Patience {
                app: Duration::from_millis(50),
                ..QUICK
            };
            tokio::spawn(attend(server, impatient, move |incoming| {
                keep.send(incoming).is_ok()
            }));
            let frame = encode_request(&create()).unwrap();
            assert_eq!(
                exchange(client, &frame, QUICK.app).await,
                Err(ChannelError::Lost)
            );
            assert!(!kept.await.unwrap().reply.is_waiting());
        });
    }
}
