//! Measuring the change once, then writing the facts the skill reads.

use super::args::{Args, resolution};
use super::lines::{package_line, surface_line, version_line};
use super::measure::measure;
use super::tools::{
    branch, cache_state, diffstat, short, uncommitted_count, unmeasured_line, version_string,
};
use anyhow::Result;

pub(super) fn scope_markdown(a: &Args) -> Result<String> {
    let resolved = resolution(&a.args);
    let ctx = repo::Flags {
        repo: a.repo.clone(),
        base: resolved.base,
        scope: Some(resolved.scope),
    }
    .resolve()?;
    let paths: Vec<String> = ctx
        .scope
        .changed_files(&ctx.repo, &ctx.base)?
        .iter()
        .filter(|c| !c.new.is_empty())
        .map(|c| c.new.clone())
        .collect();

    let mut out = String::new();
    out.push_str(&format!(
        "**Scope:** `--scope {} --base {}` · repo `{}` · branch `{}` · merge-base `{}`\n",
        ctx.scope.label(),
        ctx.base,
        ctx.repo.file_name().unwrap_or_default().to_string_lossy(),
        branch(&ctx.repo),
        short(&ctx.scope.before(&ctx.repo, &ctx.base).unwrap_or_default()),
    ));

    let (insertions, deletions) = diffstat(&ctx.repo, &ctx.base)?;
    out.push_str(&format!(
        "**Changed:** {} files (+{insertions} −{deletions}), {} uncommitted\n",
        paths.len(),
        uncommitted_count(&ctx.repo)
    ));

    let measured = measure(&paths);
    out.push_str(&format!(
        "**Measurable by krafter quality:** {}{} · **unmeasured:** {}\n",
        measured.quality,
        measured.languages(),
        unmeasured_line(&measured.unmeasured, paths.len())
    ));
    out.push_str(&package_line(&ctx, measured.contract));
    out.push_str(&version_line(&ctx));
    out.push_str(&surface_line(&ctx));
    out.push_str(&format!(
        "**Accepted findings:** {} in `.krafter/accepted`\n",
        repo::accepted::load(&ctx.repo).len()
    ));
    out.push_str(&format!(
        "**krafter:** {} · calibration cache {}\n",
        version_string(),
        cache_state(&ctx)
    ));

    if a.skill.as_deref().is_some_and(|s| s != "check")
        && measured.quality == 0
        && measured.contract == 0
    {
        out.push_str("Nothing in this change is measurable by krafter; say so and stop.\n");
    }
    Ok(out)
}
