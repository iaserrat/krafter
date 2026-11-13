use super::response::read_response;
use std::time::Duration;
use tokio::io::AsyncWriteExt;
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
