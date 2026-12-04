use crate::config::Ctx;
use crate::{cmd, http, util};
use futures::{StreamExt, stream};
use reqwest::header::{LOCATION, SERVER};
use serde_json::{Value, json};
use std::process::Command;
use std::time::Duration;

pub async fn run(args: Args, ctx: &Ctx) -> anyhow::Result<()> {
    http::guard_target(
        &format!("http://{}", args.host),
        ctx.allow_remote,
        &ctx.allow_hosts,
    )?;
    let containers = if args.docker { ps() } else { Vec::new() };
    let ports = collect(&args, &containers);
    eprintln!(
        "krafter: recon: scanning {} ports on {} (docker={})",
        ports.len(),
        args.host,
        args.docker
    );
    let open = open_ports(&args.host, &ports, args.connect_timeout_ms, ctx.concurrency).await;
    eprintln!("krafter: recon: {} open ports: {:?}", open.len(), open);
    let services = services(ctx, &args.host, &open).await?;
    cmd::emit(&json!({
        "tool": "recon", "host": args.host, "ports_scanned": ports.len(),
        "open_ports": open, "http_services": services, "docker_containers": containers,
        "hint": "feed an http_service base_url into config http.base_url, then run sweep/fuzz/race/timing against it",
    }));
    Ok(())
}

const DEFAULT_HOST: &str = "127.0.0.1";
const DEFAULT_CONNECT_TIMEOUT_MS: u64 = 400;

#[derive(clap::Args)]
pub struct Args {
    #[arg(long, default_value = DEFAULT_HOST)]
    pub host: String,
    #[arg(long)]
    pub ports: Option<String>,
    #[arg(long)]
    pub docker: bool,
    #[arg(long, default_value_t = DEFAULT_CONNECT_TIMEOUT_MS)]
    pub connect_timeout_ms: u64,
}

fn ps() -> Vec<Value> {
    let output = match Command::new("docker")
        .args(["ps", "--format", "{{json .}}"])
        .output()
    {
        Ok(out) if out.status.success() => out.stdout,
        Ok(_) => {
            eprintln!("krafter: warning: `docker ps` returned non-zero (daemon down?)");
            return Vec::new();
        }
        Err(_) => {
            eprintln!("krafter: warning: docker not found on PATH; skipping container enumeration");
            return Vec::new();
        }
    };
    String::from_utf8_lossy(&output)
        .lines()
        .filter_map(container)
        .collect()
}

fn container(line: &str) -> Option<Value> {
    let container = serde_json::from_str::<Value>(line).ok()?;
    let ports = container
        .get("Ports")
        .and_then(|p| p.as_str())
        .unwrap_or("");
    Some(json!({
        "name": container.get("Names").and_then(|v| v.as_str()),
        "image": container.get("Image").and_then(|v| v.as_str()),
        "status": container.get("Status").and_then(|v| v.as_str()),
        "ports_raw": ports,
        "host_ports": parse_host_ports(ports),
    }))
}

fn parse_host_ports(ports: &str) -> Vec<u16> {
    let mut out = ports
        .split(',')
        .filter_map(host_port_mapping)
        .collect::<Vec<_>>();
    out.sort_unstable();
    out.dedup();
    out
}

fn host_port_mapping(mapping: &str) -> Option<u16> {
    let (host_side, _) = mapping.split_once("->")?;
    host_side.rsplit(':').next()?.trim().parse().ok()
}

const PROBE_TIMEOUT: Duration = Duration::from_secs(4);
const BODY_READ_TIMEOUT: Duration = Duration::from_secs(4);

async fn services(ctx: &Ctx, host: &str, open: &[u16]) -> anyhow::Result<Vec<Value>> {
    let client = http::build_client(&http::HttpOpts {
        timeout: PROBE_TIMEOUT,
        insecure_tls: true,
        proxy: ctx.http.proxy.clone(),
        user_agent: ctx.http.user_agent.clone(),
        headers: ctx.http.headers.clone(),
    })?;
    Ok(stream::iter(open.iter().copied())
        .map(|port| fingerprint_port(client.clone(), host.to_string(), port))
        .buffer_unordered(ctx.concurrency)
        .filter_map(|x| async move { x })
        .collect()
        .await)
}

async fn fingerprint_port(client: reqwest::Client, host: String, port: u16) -> Option<Value> {
    match fingerprint(&client, "http", &host, port).await {
        Some(value) => Some(value),
        None => fingerprint(&client, "https", &host, port).await,
    }
}

async fn fingerprint(
    client: &reqwest::Client,
    scheme: &str,
    host: &str,
    port: u16,
) -> Option<Value> {
    let url = format!("{scheme}://{host}:{port}/");
    let resp = tokio::time::timeout(PROBE_TIMEOUT, client.get(url.as_str()).send())
        .await
        .ok()?
        .ok()?;
    let status = resp.status().as_u16();
    let server = http::header_str(resp.headers(), SERVER);
    let location = http::header_str(resp.headers(), LOCATION);
    // A body-read timeout or decode error must NOT discard an already-detected
    // service: fall back to an empty body (empty title), like send.rs read_response.
    let body = tokio::time::timeout(BODY_READ_TIMEOUT, resp.text())
        .await
        .ok()
        .and_then(Result::ok)
        .unwrap_or_default();
    Some(
        json!({"base_url": format!("{scheme}://{host}:{port}"), "scheme": scheme, "port": port, "status": status, "server": server, "title": util::extract_title(&body), "redirect": location}),
    )
}

fn collect(args: &Args, containers: &[Value]) -> Vec<u16> {
    let mut ports = args
        .ports
        .as_deref()
        .map(util::parse_ports)
        .unwrap_or_else(util::default_ports);
    for container in containers {
        if let Some(host_ports) = container.get("host_ports").and_then(|p| p.as_array()) {
            ports.extend(
                host_ports
                    .iter()
                    .filter_map(|p| p.as_u64().map(|n| n as u16)),
            );
        }
    }
    ports.sort_unstable();
    ports.dedup();
    ports
}

async fn open_ports(host: &str, ports: &[u16], timeout_ms: u64, concurrency: usize) -> Vec<u16> {
    let timeout = Duration::from_millis(timeout_ms);
    let mut open = stream::iter(ports.iter().copied())
        .map(|port| probe(host.to_string(), port, timeout))
        .buffer_unordered(concurrency.max(32))
        .filter_map(|x| async move { x })
        .collect::<Vec<_>>()
        .await;
    open.sort_unstable();
    open
}

async fn probe(host: String, port: u16, timeout: Duration) -> Option<u16> {
    let addr = format!("{host}:{port}");
    let open = tokio::time::timeout(timeout, tokio::net::TcpStream::connect(addr)).await;
    matches!(open, Ok(Ok(_))).then_some(port)
}
