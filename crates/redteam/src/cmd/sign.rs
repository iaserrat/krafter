use base64::Engine as _;
use hmac::{Hmac, Mac};
use serde_json::json;
use sha1::Sha1;
use sha2::Sha256;
use std::io::Read;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn run(args: Args) -> anyhow::Result<()> {
    let payload = read(&args)?;
    let signed = signed_input(&args, &payload);
    let raw = sign(
        args.algo.as_str(),
        args.secret.as_bytes(),
        signed.input.as_bytes(),
    )?;
    let signature = encode(args.encoding.as_str(), &raw)?;
    let header = header_value(args.format.as_str(), signed.timestamp, &signature);
    super::emit(&json!({
        "tool": "sign", "algo": args.algo, "encoding": args.encoding,
        "format": args.format, "timestamp": signed.timestamp, "signature": signature,
        "header_value": header, "payload_len": payload.len(),
        "hint": "send `header_value` in the receiver's expected signature header; also test wrong signatures",
    }));
    Ok(())
}

struct SignedInput {
    input: String,
    timestamp: Option<i64>,
}

fn signed_input(args: &Args, payload: &str) -> SignedInput {
    if args.format != "stripe" {
        return SignedInput {
            input: payload.to_string(),
            timestamp: None,
        };
    }
    let timestamp = args.timestamp.unwrap_or_else(now);
    SignedInput {
        input: format!("{timestamp}.{payload}"),
        timestamp: Some(timestamp),
    }
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn encode(encoding: &str, raw: &[u8]) -> anyhow::Result<String> {
    Ok(match encoding {
        "hex" => hex::encode(raw),
        "base64" => base64::engine::general_purpose::STANDARD.encode(raw),
        other => anyhow::bail!("unsupported encoding '{other}'"),
    })
}

fn header_value(format: &str, timestamp: Option<i64>, signature: &str) -> String {
    match format {
        "stripe" => format!("t={},v1={}", timestamp.unwrap(), signature),
        _ => signature.to_string(),
    }
}

#[derive(clap::Args)]
pub struct Args {
    #[arg(long)]
    pub secret: String,
    #[arg(long)]
    pub payload: Option<String>,
    #[arg(long)]
    pub payload_file: Option<PathBuf>,
    #[arg(long, default_value = "sha256", value_parser = ["sha256", "sha1"])]
    pub algo: String,
    #[arg(long, default_value = "hex", value_parser = ["hex", "base64"])]
    pub encoding: String,
    #[arg(long, default_value = "raw", value_parser = ["raw", "stripe"])]
    pub format: String,
    #[arg(long)]
    pub timestamp: Option<i64>,
}

fn sign(algo: &str, key: &[u8], msg: &[u8]) -> anyhow::Result<Vec<u8>> {
    Ok(match algo {
        "sha256" => hmac_sha256(key, msg),
        "sha1" => hmac_sha1(key, msg),
        other => anyhow::bail!("unsupported algo '{other}'"),
    })
}

fn hmac_sha256(key: &[u8], msg: &[u8]) -> Vec<u8> {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("HMAC accepts any key length");
    mac.update(msg);
    mac.finalize().into_bytes().to_vec()
}

fn hmac_sha1(key: &[u8], msg: &[u8]) -> Vec<u8> {
    let mut mac = Hmac::<Sha1>::new_from_slice(key).expect("HMAC accepts any key length");
    mac.update(msg);
    mac.finalize().into_bytes().to_vec()
}

fn read(args: &Args) -> anyhow::Result<String> {
    if let Some(payload) = &args.payload {
        return Ok(payload.clone());
    }
    if let Some(file) = &args.payload_file {
        return Ok(std::fs::read_to_string(file)?);
    }
    let mut payload = String::new();
    std::io::stdin().read_to_string(&mut payload)?;
    Ok(payload)
}
