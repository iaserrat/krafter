use super::Args;
use super::session::Session;
use crate::cmd::cov;
use crate::cmd::fuzz::FuzzState;
use crate::cmd::fuzz::Probe;
use crate::cmd::fuzz::{minimize, session};
use crate::config::Ctx;
use crate::http;
use std::collections::{HashMap, HashSet};

pub const MAX_CORPUS: usize = 4096;

pub async fn run(args: Args, ctx: &Ctx) -> anyhow::Result<()> {
    let preview = vec![format!(
        "{} {} x{} mutated requests (seed {})",
        args.method,
        args.url,
        args.max_exec,
        args.seed.unwrap_or(0)
    )];
    if ctx.authorize_mutation("fuzz", &preview)? {
        return Ok(());
    }
    let mut session = Session::start(args, ctx).await?;
    resume(&mut session);
    session.run_loop().await;
    session.save_state();
    super::emit(&session);
    Ok(())
}

struct ConfirmedMask {
    mask: u8,
    latency: u64,
}

async fn confirmed_mask(
    probe: &mut Probe<'_>,
    payload: &[u8],
    outcome: &http::Outcome,
    mut mask: u8,
) -> ConfirmedMask {
    let mut latency = outcome.latency_ms;
    if mask & cov::B_LATENCY == 0 {
        return ConfirmedMask { mask, latency };
    }
    let latency_confirmation = minimize::confirm_latency(probe, payload).await;
    if latency_confirmation.confirmed {
        latency = latency_confirmation.median;
    } else {
        mask &= !cov::B_LATENCY;
    }
    ConfirmedMask { mask, latency }
}

pub async fn offer(
    probe: &mut Probe<'_>,
    dedup: &mut HashMap<u64, cov::Repro>,
    payload: Vec<u8>,
    outcome: &http::Outcome,
    mask: u8,
    found_at: u64,
) {
    let confirmed = confirmed_mask(probe, &payload, outcome, mask).await;
    if confirmed.mask == 0 {
        return;
    }
    let key = probe.bucket(outcome, &payload);
    if replace_shorter(
        dedup,
        key,
        &payload,
        outcome,
        confirmed.mask,
        confirmed.latency,
    ) {
        return;
    }
    eprintln!(
        "krafter: new anomaly bucket {key:#018x} mask={:#04x}",
        confirmed.mask
    );
    let keep_latency = confirmed.mask & cov::B_LATENCY != 0;
    let minimized = minimize::minimize(probe, &payload, key, keep_latency).await;
    dedup.insert(
        key,
        repro(
            payload,
            minimized,
            outcome,
            confirmed.mask,
            confirmed.latency,
            found_at,
        ),
    );
}

fn replace_shorter(
    dedup: &mut HashMap<u64, cov::Repro>,
    key: u64,
    payload: &[u8],
    outcome: &http::Outcome,
    mask: u8,
    latency: u64,
) -> bool {
    let Some(existing) = dedup.get(&key) else {
        return false;
    };
    if payload.len() >= existing.payload.len() {
        return true;
    }
    dedup.insert(
        key,
        repro(
            payload.to_vec(),
            payload.to_vec(),
            outcome,
            mask,
            latency,
            existing.iter,
        ),
    );
    true
}

fn repro(
    payload: Vec<u8>,
    minimized: Vec<u8>,
    outcome: &http::Outcome,
    mask: u8,
    latency: u64,
    iter: u64,
) -> cov::Repro {
    cov::Repro {
        payload,
        minimized,
        oracle_mask: mask,
        family: cov::err_family_id(outcome),
        status: outcome.status,
        body_len: outcome.body_len,
        latency_ms: latency,
        iter,
        snippet: outcome.snippet.clone(),
    }
}

fn resume(session: &mut Session) {
    let Some(path) = &session.args.state else {
        return;
    };
    let Ok(state) = FuzzState::load(path) else {
        return;
    };
    let before = session.corpus.len();
    let parts = state.into_parts();
    // Dedup against seeds already built by start() so resume never re-injects them.
    let mut have: HashSet<Vec<u8>> = session.corpus.iter().map(|s| s.buf.clone()).collect();
    for buf in parts.corpus {
        if have.insert(buf.clone()) {
            session.corpus.push(session::mk_seed(buf));
        }
    }
    session.seen.extend(parts.seen);
    for (key, finding) in parts.findings {
        session.dedup.entry(key).or_insert(finding);
    }
    eprintln!(
        "krafter: resumed from {}: +{} corpus, {} coverage buckets, {} findings",
        path.display(),
        session.corpus.len() - before,
        session.seen.len(),
        session.dedup.len()
    );
}
