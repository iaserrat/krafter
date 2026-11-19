//! The route each changed file serves, from triage's hits, so a step can name
//! the endpoint instead of a placeholder.

use crate::cmd::triage;
use std::collections::BTreeMap;

/// One route a changed file declares.
#[derive(Clone)]
pub(super) struct Route {
    pub line: u32,
    pub path: String,
}

/// A file's routes, keyed by its repository-relative path.
pub(super) type Routes = BTreeMap<String, Vec<Route>>;

pub(super) fn route_hints(hits: &triage::scan::HitsByFile) -> Routes {
    let mut out: Routes = BTreeMap::new();
    for (path, file_hits) in hits {
        for hit in file_hits {
            if hit.kind != triage::rules::Kind::Route {
                continue;
            }
            let Some(route) = hit.route.clone() else {
                continue;
            };
            out.entry(path.clone()).or_default().push(Route {
                line: hit.line,
                path: route,
            });
        }
    }
    out
}

/// The route declared closest to a changed line.
pub(super) fn nearest_route(routes: Option<&Vec<Route>>, line: u32) -> Option<Route> {
    routes?
        .iter()
        .min_by_key(|route| route.line.abs_diff(line))
        .cloned()
}
