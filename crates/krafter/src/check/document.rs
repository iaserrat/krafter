//! The whole document: three measured sections, one gate each, one headline.

use super::Args;
use super::gate::{contract_gate, max, quality_gate, required_bump, surface_gate, union};
use anyhow::Result;
use serde_json::{Value, json};

pub fn document(a: &Args, ctx: &repo::Ctx) -> Result<Value> {
    let quality = quality::cmd::assess::document(&quality::cmd::assess::Args { top: a.top }, ctx)?;
    let dup = quality::cmd::dup::document(&Default::default(), ctx)?;
    let coupling = quality::cmd::coupling::document(&Default::default(), ctx)?;
    let contract = contract::cmd::assess::document(&Default::default(), ctx)?;
    let surface = redteam::triage_document(ctx)?;

    let version = contract::version_check(ctx, required_bump(&contract));
    let quality_gate = quality_gate(&quality, &dup, &coupling);
    let contract_gate = contract_gate(&contract, &version);
    let surface_gate = surface_gate(&surface);

    Ok(json!({
        "tool": "check",
        "schema": "krafter.check/v1",
        "scope": {
            "mode": ctx.scope.label(),
            "base": ctx.base,
            "repo": ctx.repo.to_string_lossy(),
        },
        "quality": {
            "gate": quality_gate,
            "candidates": quality["candidates"],
            "dup": dup["clone_groups"],
            "coupling": coupling["pairs"],
        },
        "contract": {
            "gate": contract_gate,
            "semver_impact": contract["semver_impact"],
            "version_check": version,
            "candidates": contract["candidates"],
        },
        "surface": {
            "gate": surface_gate,
            "entry_points": surface["routes"],
            "changed": surface["changed"],
            "unmeasured": surface["unmeasured"],
        },
        "gate": max(quality_gate, max(contract_gate, surface_gate)),
        "unmeasured": union(&[&quality["unmeasured"], &contract["unmeasured"]]),
    }))
}
