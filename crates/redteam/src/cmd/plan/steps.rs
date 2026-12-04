//! Class to probe, and the exact command that proves it. The placeholders are
//! deliberate: a plan that invents a parameter name would send the agent to the
//! wrong URL, which is worse than telling it what to read.

use crate::cmd::ledger::row;

pub struct Template {
    pub probe: &'static str,
    /// The command after the global flags. `$BASE`, `<ROUTE>` and `<PARAM>` are
    /// filled by the caller from `--base-url` and the handler it reads.
    pub command: &'static str,
    pub needs: &'static [&'static str],
    pub mutating: bool,
    pub consent: bool,
}

const BASE: &str = "base_url";
const ROUTE: &str = "route";
const PARAM: &str = "route_param";
const IDENTITY: &str = "identity_b";
const TOKEN: &str = "jwt_token";
const SECRET: &str = "webhook_secret";

pub fn template(class: &str) -> Option<Template> {
    if let Some(command) = row::manual(class) {
        return Some(Template {
            probe: "manual",
            command,
            needs: &["artifact"],
            mutating: false,
            consent: false,
        });
    }
    let probe = row::required_probe(class)?;
    Some(match probe {
        "fuzz" => Template {
            probe,
            command: "fuzz --url '$BASE<ROUTE>?<PARAM>={FUZZ}' --payloads sqli",
            needs: &[BASE, ROUTE, PARAM],
            mutating: false,
            consent: false,
        },
        "sweep" => Template {
            probe,
            command: "sweep --url '$BASE<ROUTE>/{id}' --range 1-50 --compare b",
            needs: &[BASE, ROUTE, IDENTITY],
            mutating: false,
            consent: false,
        },
        "traverse" => Template {
            probe,
            command: "traverse --url '$BASE<ROUTE>?<PARAM>={FUZZ}' --match-substr <MARKER>",
            needs: &[BASE, ROUTE, PARAM],
            mutating: false,
            consent: false,
        },
        "redirect" => Template {
            probe,
            command: "redirect --url '$BASE<ROUTE>?<PARAM>={FUZZ}'",
            needs: &[BASE, ROUTE, PARAM],
            mutating: false,
            consent: false,
        },
        "ssti" => Template {
            probe,
            command: "ssti --url '$BASE<ROUTE>?<PARAM>={FUZZ}'",
            needs: &[BASE, ROUTE, PARAM],
            mutating: false,
            consent: false,
        },
        "hostheader" => Template {
            probe,
            command: "hostheader --url '$BASE/'",
            needs: &[BASE],
            mutating: false,
            consent: false,
        },
        "jwt" => Template {
            probe,
            command: "jwt --token <TOKEN> --verify-url '$BASE<ROUTE>'",
            needs: &[BASE, ROUTE, TOKEN],
            mutating: false,
            consent: false,
        },
        "callback" => Template {
            probe,
            command: "callback --port 9099  # then send $BASE<ROUTE>?<PARAM>=http://127.0.0.1:9099/rtk-canary",
            needs: &[BASE, ROUTE, PARAM],
            mutating: false,
            consent: false,
        },
        other => return origin_template(other),
    })
}

// Probes aimed at the origin rather than at one finding's route.

fn origin_template(probe: &'static str) -> Option<Template> {
    Some(match probe {
        // Origin-level probes do not depend on the finding's route.
        "headers" => Template {
            probe,
            command: "headers --url '$BASE/'",
            needs: &[BASE],
            mutating: false,
            consent: false,
        },
        "cors" => Template {
            probe,
            command: "cors --url '$BASE/' --preflight",
            needs: &[BASE],
            mutating: false,
            consent: false,
        },
        "discover" => Template {
            probe,
            command: "discover",
            needs: &[BASE],
            mutating: false,
            consent: false,
        },
        "sign" => Template {
            probe,
            command: "sign --secret <SECRET> --format stripe --payload '<BODY>'",
            needs: &[SECRET],
            mutating: false,
            consent: false,
        },
        "bopla" => Template {
            probe,
            command: "bopla --url '$BASE<ROUTE>' --read-url '$BASE<READ_ROUTE>' --field is_admin=true",
            needs: &[BASE, ROUTE],
            mutating: true,
            consent: true,
        },
        "race" => Template {
            probe,
            command: "race --url '$BASE<ROUTE>' --count 20",
            needs: &[BASE, ROUTE],
            mutating: true,
            consent: true,
        },
        "matrix" => Template {
            probe,
            command: "matrix --url '$BASE<ROUTE>' --methods GET,POST,DELETE --profiles b",
            needs: &[BASE, ROUTE, IDENTITY],
            mutating: true,
            consent: true,
        },
        "smuggle" => Template {
            probe,
            command: "smuggle --url $BASE",
            needs: &[BASE],
            mutating: true,
            consent: true,
        },
        "gql" => Template {
            probe,
            command: "gql --url $BASE --introspection --batching --aliasing",
            needs: &[BASE],
            mutating: false,
            consent: false,
        },
        "timing" => Template {
            probe,
            command: "timing --url '$BASE<ROUTE>' --body '<BODY>' --a-value <VALID> --b-value <INVALID>",
            needs: &[BASE, ROUTE],
            mutating: false,
            consent: false,
        },
        _ => return None,
    })
}
