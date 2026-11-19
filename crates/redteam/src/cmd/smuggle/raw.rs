use super::response::read_response;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time;

pub struct RawOutcome {
    pub status: u16,
    pub body_raw: Vec<u8>,
    pub error: Option<String>,
}

pub async fn raw_request(host: &str, port: u16, raw: &[u8], timeout_ms: u64) -> RawOutcome {
    let addr = format!("{host}:{port}");
    let connect = time::timeout(Duration::from_millis(timeout_ms), TcpStream::connect(&addr));
    let Ok(Ok(mut stream)) = connect.await else {
        return RawOutcome {
            status: 0,
            body_raw: vec![],
            error: Some("connect failed".into()),
        };
    };
    if stream.write_all(raw).await.is_err() {
        return RawOutcome {
            status: 0,
            body_raw: vec![],
            error: Some("write failed".into()),
        };
    }
    match read_response(&mut stream, timeout_ms).await {
        Ok(o) => o,
        Err(e) => RawOutcome {
            status: 0,
            body_raw: vec![],
            error: Some(e),
        },
    }
}

/// Send the desync payload and the follow-up request on ONE connection, then
/// read whatever comes back. A queue poison shows up as the smuggled request
/// being answered on that connection; two sockets cannot show it at all.
pub async fn pipeline(
    host: &str,
    port: u16,
    desync: &[u8],
    followup: &[u8],
    settle_ms: u64,
    canary: &str,
    timeout_ms: u64,
) -> PipelineOutcome {
    let addr = format!("{host}:{port}");
    let Ok(Ok(mut stream)) =
        time::timeout(Duration::from_millis(timeout_ms), TcpStream::connect(&addr)).await
    else {
        return PipelineOutcome::failed("connect failed");
    };
    if stream.write_all(desync).await.is_err() {
        return PipelineOutcome::failed("write failed");
    }
    time::sleep(Duration::from_millis(settle_ms)).await;
    if stream.write_all(followup).await.is_err() {
        return PipelineOutcome::failed("follow-up write failed");
    }
    let mut stream_bytes: Vec<u8> = Vec::new();
    let mut buf = [0u8; 4096];
    loop {
        match time::timeout(Duration::from_millis(timeout_ms), stream.read(&mut buf)).await {
            Ok(Ok(0)) => break,
            Ok(Ok(n)) => stream_bytes.extend_from_slice(&buf[..n]),
            Ok(Err(e)) => return PipelineOutcome::failed(&format!("read failed: {e}")),
            Err(_) => break,
        }
    }
    let canary_seen = !canary.is_empty() && String::from_utf8_lossy(&stream_bytes).contains(canary);
    PipelineOutcome {
        bytes: stream_bytes.len(),
        canary_seen,
        error: None,
    }
}

pub struct PipelineOutcome {
    pub bytes: usize,
    pub canary_seen: bool,
    pub error: Option<String>,
}

impl PipelineOutcome {
    fn failed(reason: &str) -> Self {
        Self {
            bytes: 0,
            canary_seen: false,
            error: Some(reason.to_string()),
        }
    }
}
