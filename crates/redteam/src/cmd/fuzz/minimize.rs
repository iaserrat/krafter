use crate::cmd::cov;
use crate::cmd::fuzz::Probe;

const CONFIRMATION_REPS: usize = 3;
const LATENCY_MAJORITY_FACTOR: usize = 2;
const NO_LATENCY: u64 = 0;

pub(super) struct LatencyConfirmation {
    pub confirmed: bool,
    pub median: u64,
}

pub async fn confirm_latency(probe: &mut Probe<'_>, payload: &[u8]) -> LatencyConfirmation {
    let mut lats = Vec::new();
    for _ in 0..CONFIRMATION_REPS {
        match probe.send(payload).await {
            Some(outcome) => lats.push(outcome.latency_ms),
            None => break,
        }
    }
    if lats.is_empty() {
        return LatencyConfirmation {
            confirmed: false,
            median: NO_LATENCY,
        };
    }
    let over = lats
        .iter()
        .filter(|&&lat| lat as f64 > probe.lat_lower)
        .count();
    lats.sort_unstable();
    LatencyConfirmation {
        confirmed: over * LATENCY_MAJORITY_FACTOR > lats.len(),
        median: lats[lats.len() / LATENCY_MAJORITY_FACTOR],
    }
}

async fn alphabet(probe: &mut Probe<'_>, cur: &mut Vec<u8>, target: u64, keep_latency: bool) {
    let mut alphabet: Vec<u8> = cur
        .iter()
        .copied()
        .filter(|&v| v != cov::NORM_BYTE)
        .collect();
    alphabet.sort_unstable();
    alphabet.dedup();
    for value in alphabet {
        let cand = cur
            .iter()
            .map(|&c| if c == value { cov::NORM_BYTE } else { c })
            .collect::<Vec<_>>();
        if fires_same(probe, &cand, target, keep_latency).await {
            *cur = cand;
        }
    }
}

async fn bytes(probe: &mut Probe<'_>, cur: &mut [u8], target: u64, keep_latency: bool) {
    for i in 0..cur.len() {
        if cur[i] == cov::NORM_BYTE {
            continue;
        }
        let mut cand = cur.to_vec();
        cand[i] = cov::NORM_BYTE;
        if fires_same(probe, &cand, target, keep_latency).await {
            cur[i] = cov::NORM_BYTE;
        }
    }
}

pub async fn minimize(
    probe: &mut Probe<'_>,
    payload: &[u8],
    target: u64,
    keep_latency: bool,
) -> Vec<u8> {
    let mut cur = payload.to_vec();
    delete_blocks(probe, &mut cur, target, keep_latency).await;
    alphabet(probe, &mut cur, target, keep_latency).await;
    bytes(probe, &mut cur, target, keep_latency).await;
    cur
}

async fn delete_blocks(probe: &mut Probe<'_>, cur: &mut Vec<u8>, target: u64, keep_latency: bool) {
    let mut blk = (cur.len() / 16).next_power_of_two().max(1);
    loop {
        if probe.exhausted() {
            return;
        }
        let removed = pass(probe, cur, target, keep_latency, blk).await;
        if blk == 1 && !removed {
            break;
        }
        blk = if blk == 1 { 1 } else { blk / 2 };
    }
}

async fn pass(
    probe: &mut Probe<'_>,
    cur: &mut Vec<u8>,
    target: u64,
    keep_latency: bool,
    blk: usize,
) -> bool {
    let (mut pos, mut removed) = (0, false);
    while pos < cur.len() {
        let end = (pos + blk).min(cur.len());
        let mut cand = cur.clone();
        cand.drain(pos..end);
        if !cand.is_empty() && fires_same(probe, &cand, target, keep_latency).await {
            *cur = cand;
            removed = true;
        } else {
            pos += blk;
        }
    }
    removed
}

const LATENCY_CONFIRM_REPS: usize = 3;
const STRUCTURAL_CONFIRM_REPS: usize = 1;
const TEST_MAJORITY_FACTOR: u32 = 2;

async fn fires_same(probe: &mut Probe<'_>, cand: &[u8], target: u64, keep_latency: bool) -> bool {
    let reps = if keep_latency {
        LATENCY_CONFIRM_REPS
    } else {
        STRUCTURAL_CONFIRM_REPS
    };
    let (mut hits, mut sent) = (0, 0);
    for _ in 0..reps {
        let Some(outcome) = probe.send(cand).await else {
            break;
        };
        sent += 1;
        let lat_ok = !keep_latency || outcome.latency_ms as f64 > probe.lat_lower;
        hits += (probe.bucket(&outcome, cand) == target && lat_ok) as u32;
    }
    sent > 0 && hits * TEST_MAJORITY_FACTOR > sent
}
