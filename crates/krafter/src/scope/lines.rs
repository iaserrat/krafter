//! The facts that need the contract engine or the rule table to answer.

pub(super) fn package_line(ctx: &repo::Ctx, contract_measured: usize) -> String {
    let package = contract::pkg::package(&ctx.repo, None);
    format!(
        "**Measurable by krafter contract:** {contract_measured} · package kind `{}` ({}, {}) · entry points {}\n",
        package.kind,
        if package.name.is_empty() {
            "unnamed".to_string()
        } else {
            format!("{} `{}`", package.tool, package.name)
        },
        if package.published {
            "published"
        } else {
            "not published"
        },
        if package.entry_points.is_empty() {
            "none".to_string()
        } else {
            package.entry_points.join(", ")
        }
    )
}

pub(super) fn version_line(ctx: &repo::Ctx) -> String {
    let version = contract::version_check(ctx, "none");
    format!(
        "**Version:** base `{}`, head `{}`\n",
        version["base_version"].as_str().unwrap_or("-"),
        version["head_version"].as_str().unwrap_or("-"),
    )
}

pub(super) fn surface_line(ctx: &repo::Ctx) -> String {
    let Ok(triage) = redteam::triage_document(ctx) else {
        return String::new();
    };
    let entry = triage["routes"].as_array().map(Vec::len).unwrap_or(0);
    let sinks = triage["changed"]
        .as_array()
        .map(|rows| rows.iter().filter(|r| r["class"] == "sink").count())
        .unwrap_or(0);
    format!("**Attack surface (triage):** {entry} entry point(s), {sinks} sink(s) changed\n")
}
