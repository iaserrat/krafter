use super::Args;
use super::injector::Injector;
use crate::cmd::{cov, fuzz, mut_engine};
use crate::http;
use futures::{StreamExt, stream};
use std::collections::{HashMap, HashSet};
use std::time::Instant;

mod batch;
mod start;
mod warmup;

const SEND_SNIPPET_LEN: usize = 200;

impl Session {
    pub async fn execute_seed(&mut self, idx: usize) -> Vec<BatchResult> {
        let batch = self.children(idx);
        let inj = self.inj.clone();
        let client = self.client.clone();
        let mut results = stream::iter(batch.into_iter().map(move |case| {
            let client = client.clone();
            let inj = inj.clone();
            async move { send_case(&client, &inj, case).await }
        }))
        .buffer_unordered(self.conc)
        .collect::<Vec<_>>()
        .await;
        self.exec += results.len() as u64;
        results.sort_by_key(|result| result.order);
        results
    }
}

async fn send_case(
    client: &reqwest::Client,
    inj: &crate::cmd::fuzz::injector::Injector,
    case: ChildCase,
) -> BatchResult {
    BatchResult {
        order: case.order,
        payload: case.payload,
        outcome: send_guarded(client, inj, case.spec).await,
    }
}

async fn send_guarded(
    client: &reqwest::Client,
    inj: &crate::cmd::fuzz::injector::Injector,
    spec: http::RequestSpec,
) -> http::Outcome {
    if inj.guard_rendered(&spec.url) {
        http::send_once(client, &spec, SEND_SNIPPET_LEN).await
    } else {
        http::Outcome {
            error: Some("guard: rendered host not local".into()),
            ..Default::default()
        }
    }
}

impl Session {
    pub async fn fold_results(&mut self, idx: usize, results: &[BatchResult]) -> u64 {
        let base_idx = self.corpus.len();
        let (mut parent_nfuzz_add, mut seed_new, mut round_new) = (0u32, 0u64, 0u64);
        let mut new_seeds = Vec::new();
        for result in results {
            let nk = cov::novelty_key(&result.outcome, &self.canary, &result.payload);
            if self.seen.insert(nk) {
                round_new += 1;
                seed_new += 1;
                let new_idx = base_idx + new_seeds.len();
                new_seeds.push(mk_seed(result.payload.clone()));
                fuzz::dictionary::harvest(
                    &mut self.dict,
                    &mut self.dict_set,
                    &result.outcome.body_raw,
                );
                self.top_rated.insert(nk, new_idx);
            } else {
                parent_nfuzz_add = parent_nfuzz_add.saturating_add(1);
            }
            self.offer(result.payload.clone(), &result.outcome).await;
        }
        self.corpus[idx].fuzz_level += 1;
        self.corpus[idx].n_fuzz = self.corpus[idx].n_fuzz.saturating_add(parent_nfuzz_add);
        self.corpus[idx].barren = seed_new == 0;
        if self.corpus.len() < fuzz::mutate::MAX_CORPUS {
            self.corpus.extend(new_seeds);
        }
        round_new
    }

    async fn offer(&mut self, payload: Vec<u8>, outcome: &crate::http::Outcome) {
        let mask = cov::oracle_mask(outcome, &self.base, &self.canary, &payload, self.lat_lower);
        if mask == 0 {
            return;
        }
        let found_at = self.exec;
        let mut probe = fuzz::Probe {
            client: &self.client,
            inj: &self.inj,
            base: &self.base,
            canary: &self.canary,
            lat_lower: self.lat_lower,
            max_exec: self.max_exec,
            exec: &mut self.exec,
        };
        fuzz::mutate::offer(
            &mut probe,
            &mut self.dedup,
            payload,
            outcome,
            mask,
            found_at,
        )
        .await;
    }
}

pub struct Session {
    pub args: Args,
    pub client: reqwest::Client,
    pub inj: Injector,
    pub rng: mut_engine::Rng,
    pub seed_val: u64,
    pub canary: String,
    pub base: crate::http::Outcome,
    pub lat_lower: f64,
    pub exec: u64,
    pub max_exec: u64,
    pub conc: usize,
    pub corpus: Vec<mut_engine::Seed>,
    pub dict: Vec<Vec<u8>>,
    pub dict_set: HashSet<Vec<u8>>,
    pub seen: HashSet<u64>,
    pub top_rated: HashMap<u64, usize>,
    pub dedup: HashMap<u64, cov::Repro>,
    pub started: Instant,
    pub rounds: u64,
    pub plateau_count: u64,
    pub plateau_hit: bool,
}

pub(super) struct ChildCase {
    pub order: usize,
    pub spec: crate::http::RequestSpec,
    pub payload: Vec<u8>,
}

pub(super) struct BatchResult {
    pub order: usize,
    pub payload: Vec<u8>,
    pub outcome: crate::http::Outcome,
}

pub(super) fn mk_seed(buf: Vec<u8>) -> mut_engine::Seed {
    mut_engine::Seed {
        buf,
        fuzz_level: 0,
        n_fuzz: 1,
        favored: false,
        barren: false,
    }
}

impl Session {
    pub async fn run_loop(&mut self) {
        while self.exec < self.max_exec && !self.time_expired() {
            self.rounds += 1;
            let round_new = self.run_round().await;
            self.after_round(round_new);
            if self.plateau_hit {
                break;
            }
        }
    }

    async fn run_round(&mut self) -> u64 {
        let pending_favored = self.mark_favored();
        let snapshot = self.corpus.len();
        let mut round_new = 0;
        for idx in 0..snapshot {
            if self.exec >= self.max_exec {
                break;
            }
            if self.should_skip(idx, pending_favored) {
                continue;
            }
            let results = self.execute_seed(idx).await;
            round_new += self.fold_results(idx, &results).await;
        }
        round_new
    }

    fn after_round(&mut self, round_new: u64) {
        eprintln!(
            "krafter: round {}: execs {}/{} unique={} anomalies={} corpus={}",
            self.rounds,
            self.exec,
            self.max_exec,
            self.seen.len(),
            self.dedup.len(),
            self.corpus.len()
        );
        self.save_state();
        self.plateau_count = if round_new == 0 {
            self.plateau_count + 1
        } else {
            0
        };
        if self.plateau_count >= self.args.plateau as u64 {
            self.plateau_hit = true;
        }
    }

    fn time_expired(&self) -> bool {
        self.args
            .max_time_secs
            .is_some_and(|limit| self.started.elapsed().as_secs() >= limit)
    }

    pub fn save_state(&self) {
        if let Some(path) = &self.args.state
            && let Err(e) = fuzz::FuzzState::save(path, self)
        {
            eprintln!("krafter: warning: state save failed: {e}");
        }
    }
}
