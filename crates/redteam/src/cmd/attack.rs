//! The one attack-class table. Every other place that maps a finding class to a
//! probe — the ledger gate, the plan's command, the scanner's output — reads it
//! here, so the mapping cannot drift between them.
//!
//! `probe` is the one probe whose result the ledger accepts as proof of a class;
//! `MANUAL` marks a class no HTTP probe can prove. `ceiling` is the strongest
//! status that probe can emit for the class: `PROVEN` for a real oracle, `LIKELY`
//! for a statistical or name-based signal, `MANUAL` for a hand-run step. The ledger
//! gate closes a row on the class's own probe reaching PROVEN, COULD-NOT-REPRODUCE,
//! or LIKELY where LIKELY is the ceiling; a manual class closes only by explicit block.

use crate::cmd::ledger::row::{LIKELY, PROVEN};

pub const MANUAL: &str = "manual";

pub struct Class {
    /// Canonical class name; also what the scanner emits.
    pub name: &'static str,
    /// Other spellings an agent or a rule may use for the same class.
    pub aliases: &'static [&'static str],
    /// The probe that proves it, or `MANUAL`.
    pub probe: &'static str,
    /// The strongest status `probe` can reach: `PROVEN`, `LIKELY` or `MANUAL`.
    pub ceiling: &'static str,
    /// The plan command after the global flags, or the manual instruction.
    pub command: &'static str,
    /// Inputs the command needs before it can run; `missing` in the plan.
    pub needs: &'static [&'static str],
    pub mutating: bool,
    pub consent: bool,
}

pub const BASE: &str = "base_url";
pub const ROUTE: &str = "route";
pub const PARAM: &str = "route_param";
pub const IDENTITY: &str = "identity_b";
pub const TOKEN: &str = "jwt_token";
pub const SECRET: &str = "webhook_secret";
pub const ARTIFACT: &str = "artifact";

const INJECTION_NEEDS: &[&str] = &[BASE, ROUTE, PARAM];

// Proof is a marker the injected payload produces and the baseline page lacks
// (`--match-substr`). The operator fills `<MARKER>` with a string the exploit
// would print (a DB error, an echoed token, file content); without it fuzz tops
// out at LIKELY, so these classes block until a real marker proves them.
pub const TABLE: &[Class] = &[
    Class {
        name: "idor",
        aliases: &["bola", "bola_read", "data-exposure", "data_exposure"],
        probe: "sweep",
        ceiling: PROVEN,
        command: "sweep --url '$BASE<ROUTE>/{id}' --range 1-50 --compare b",
        needs: &[BASE, ROUTE, IDENTITY],
        mutating: false,
        consent: false,
    },
    Class {
        name: "sql_injection",
        aliases: &["injection"],
        probe: "fuzz",
        ceiling: PROVEN,
        command: "fuzz --url '$BASE<ROUTE>?<PARAM>={FUZZ}' --payloads sqli --match-substr <MARKER>",
        needs: INJECTION_NEEDS,
        mutating: false,
        consent: false,
    },
    Class {
        name: "nosql_injection",
        aliases: &[],
        probe: "fuzz",
        ceiling: PROVEN,
        command: "fuzz --url '$BASE<ROUTE>?<PARAM>={FUZZ}' --payloads nosql --match-substr <MARKER>",
        needs: INJECTION_NEEDS,
        mutating: false,
        consent: false,
    },
    Class {
        name: "command_injection",
        aliases: &[
            "code_injection",
            "ldap_injection",
            "xpath_injection",
            "header_injection",
            "redos",
            "prototype_pollution",
            "deserialization",
        ],
        probe: "fuzz",
        ceiling: PROVEN,
        command: "fuzz --url '$BASE<ROUTE>?<PARAM>={FUZZ}' --wordlist <PAYLOADS> --match-substr <MARKER>",
        needs: INJECTION_NEEDS,
        mutating: false,
        consent: false,
    },
    Class {
        name: "path_traversal",
        aliases: &["lfi"],
        probe: "fuzz",
        ceiling: PROVEN,
        command: "fuzz --url '$BASE<ROUTE>?<PARAM>={FUZZ}' --payloads traversal --match-substr root:",
        needs: INJECTION_NEEDS,
        mutating: false,
        consent: false,
    },
    Class {
        name: "ssti",
        aliases: &[],
        probe: "fuzz",
        ceiling: PROVEN,
        command: "fuzz --url '$BASE<ROUTE>?<PARAM>={FUZZ}' --payloads ssti --match-substr 4011",
        needs: INJECTION_NEEDS,
        mutating: false,
        consent: false,
    },
    Class {
        name: "open_redirect",
        aliases: &[],
        probe: "redirect",
        ceiling: PROVEN,
        command: "redirect --url '$BASE<ROUTE>?<PARAM>={FUZZ}'",
        needs: INJECTION_NEEDS,
        mutating: false,
        consent: false,
    },
    Class {
        name: "jwt_no_verify",
        aliases: &["jwt", "broken-auth"],
        probe: "jwt",
        ceiling: PROVEN,
        command: "jwt --token <TOKEN> --verify-url '$BASE<ROUTE>'",
        needs: &[BASE, ROUTE, TOKEN],
        mutating: false,
        consent: false,
    },
    Class {
        name: "ssrf",
        aliases: &["xxe"],
        probe: "callback",
        ceiling: PROVEN,
        command: "callback --port 9099  # then send $BASE<ROUTE>?<PARAM>=http://127.0.0.1:9099/rtk-canary",
        needs: INJECTION_NEEDS,
        mutating: false,
        consent: false,
    },
    Class {
        name: "cors_misconfig",
        aliases: &["cors"],
        probe: "cors",
        ceiling: PROVEN,
        command: "cors --url '$BASE/' --preflight",
        needs: &[BASE],
        mutating: false,
        consent: false,
    },
    Class {
        name: "insecure_cookie",
        aliases: &["headers"],
        probe: "headers",
        ceiling: PROVEN,
        command: "headers --url '$BASE/'",
        needs: &[BASE],
        mutating: false,
        consent: false,
    },
    Class {
        name: "mass_assignment",
        aliases: &["mass-assignment", "bopla"],
        probe: "bopla",
        ceiling: PROVEN,
        command: "bopla --url '$BASE<ROUTE>' --read-url '$BASE<READ_ROUTE>' --field is_admin=true",
        needs: &[BASE, ROUTE],
        mutating: true,
        consent: true,
    },
    Class {
        name: "function-level-authz",
        aliases: &["function_level_authz"],
        probe: "matrix",
        ceiling: PROVEN,
        command: "matrix --url '$BASE<ROUTE>' --methods GET,POST,DELETE --profiles b",
        needs: &[BASE, ROUTE, IDENTITY],
        mutating: true,
        consent: true,
    },
    Class {
        name: "smuggling",
        aliases: &["smuggle"],
        probe: "smuggle",
        ceiling: PROVEN,
        command: "smuggle --url $BASE",
        needs: &[BASE],
        mutating: true,
        consent: true,
    },
    Class {
        name: "graphql",
        aliases: &["gql"],
        probe: "gql",
        ceiling: PROVEN,
        command: "gql --url $BASE --introspection --batching --aliasing",
        needs: &[BASE],
        mutating: false,
        consent: false,
    },
    // LIKELY ceiling: the probe finds a signal it cannot turn into proof on its own.
    Class {
        name: "debug_enabled",
        aliases: &["discovery"],
        probe: "discover",
        ceiling: LIKELY,
        command: "discover",
        needs: &[BASE],
        mutating: false,
        consent: false,
    },
    Class {
        name: "business-flow",
        aliases: &["race"],
        probe: "race",
        ceiling: LIKELY,
        command: "race --url '$BASE<ROUTE>' --count 20",
        needs: &[BASE, ROUTE],
        mutating: true,
        consent: true,
    },
    Class {
        name: "enumeration",
        aliases: &["timing"],
        probe: "timing",
        ceiling: LIKELY,
        command: "timing --url '$BASE<ROUTE>' --body '<BODY>' --a-value <VALID> --b-value <INVALID>",
        needs: &[BASE, ROUTE],
        mutating: false,
        consent: false,
    },
    // MANUAL: no HTTP probe proves these. The command is the step a human runs.
    Class {
        name: "weak_tls",
        aliases: &[],
        probe: MANUAL,
        ceiling: MANUAL,
        command: "# prove the TLS version with the handshake: openssl s_client -connect <HOST>:<PORT> -tls1",
        needs: &[ARTIFACT],
        mutating: false,
        consent: false,
    },
    Class {
        name: "weak_crypto",
        aliases: &[],
        probe: MANUAL,
        ceiling: MANUAL,
        command: "# prove a broken hash by cracking the artifact, not by a probe: hashcat -m 0 <HASH> <WORDLIST>",
        needs: &[ARTIFACT],
        mutating: false,
        consent: false,
    },
    Class {
        name: "hardcoded_secret",
        aliases: &[],
        probe: MANUAL,
        ceiling: MANUAL,
        command: "# prove a leaked secret by using it against the service that issued it; record the response",
        needs: &[ARTIFACT],
        mutating: false,
        consent: false,
    },
    Class {
        name: "insecure_random",
        aliases: &[],
        probe: MANUAL,
        ceiling: MANUAL,
        command: "# prove predictability: collect <SAMPLE> outputs from one seed, predict the next, record both",
        needs: &[ARTIFACT],
        mutating: false,
        consent: false,
    },
    Class {
        name: "tls_no_verify",
        aliases: &[],
        probe: MANUAL,
        ceiling: MANUAL,
        command: "# prove the client skips verification: present a self-signed cert and show the client still connects",
        needs: &[ARTIFACT],
        mutating: false,
        consent: false,
    },
    Class {
        name: "xss",
        aliases: &[],
        probe: MANUAL,
        ceiling: MANUAL,
        command: "# prove script runs: load the page with <PARAM>=<img src=x onerror=alert(1)> in a browser; record the alert",
        needs: &[ARTIFACT],
        mutating: false,
        consent: false,
    },
    Class {
        name: "host_header",
        aliases: &["hostheader"],
        probe: MANUAL,
        ceiling: MANUAL,
        command: "# prove reflection: curl -H 'Host: rtk-canary.invalid' <URL>; record the canary in the body or Location",
        needs: &[ARTIFACT],
        mutating: false,
        consent: false,
    },
    Class {
        name: "webhooks",
        aliases: &[],
        probe: MANUAL,
        ceiling: MANUAL,
        command: "sign --secret <SECRET> --format stripe --payload '<BODY>'  # then replay the signed request and record the response",
        needs: &[SECRET],
        mutating: false,
        consent: false,
    },
];

/// The class entry for `name` or any of its aliases, case-insensitive.
pub fn lookup(name: &str) -> Option<&'static Class> {
    let name = name.to_ascii_lowercase();
    TABLE
        .iter()
        .find(|c| c.name == name || c.aliases.contains(&name.as_str()))
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_probe_in_the_table_is_documented() {
        let doc = include_str!("../../../../skills/red-team/references/probes.md");
        for class in super::TABLE.iter().filter(|c| c.probe != super::MANUAL) {
            let row = format!("| `{}", class.probe);
            assert!(
                doc.contains(&row),
                "probes.md has no row for `{}`",
                class.probe
            );
        }
    }
}
