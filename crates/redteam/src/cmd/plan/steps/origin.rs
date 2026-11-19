//! Probes aimed at the origin rather than at one finding's route.

use super::Template;
use super::{BASE, IDENTITY, ROUTE, SECRET};

pub(super) fn template(probe: &'static str) -> Option<Template> {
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
