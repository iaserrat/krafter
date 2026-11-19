//! Which probe each class must be proven with, and which classes no probe can
//! prove at all.

/// Classes no probe can prove, with the step that can. A manual step is an
/// instruction in the plan, never a ledger gate.
pub fn manual(class: &str) -> Option<&'static str> {
    Some(match class.to_ascii_lowercase().as_str() {
        "weak_tls" => {
            "# prove the TLS version with the handshake: openssl s_client -connect <HOST>:<PORT> -tls1"
        }
        "weak_crypto" => {
            "# prove a broken hash by cracking the artifact, not by a probe: hashcat -m 0 <HASH> <WORDLIST>"
        }
        "hardcoded_secret" => {
            "# prove a leaked secret by using it against the service that issued it; record the response"
        }
        "insecure_random" => {
            "# prove predictability: collect <SAMPLE> outputs from one seed, predict the next, record both"
        }
        _ => return None,
    })
}

/// The probe each class must be proven with, from references/probes.md.
pub fn required_probe(class: &str) -> Option<&'static str> {
    Some(match class.to_ascii_lowercase().as_str() {
        "idor"
        | "bola"
        | "data-exposure"
        | "nosql_injection"
        | "prototype_pollution"
        | "bola_read" => "sweep",
        "sql_injection" | "command_injection" | "code_injection" | "deserialization" => "fuzz",
        "ssti" => "ssti",
        "debug_enabled" => "discover",
        "insecure_cookie" | "tls_no_verify" => "headers",
        // No HTTP probe proves these: the handshake, a crack, or use of the
        // secret does. `manual` names the step; they never gate the ledger.
        "weak_tls" | "weak_crypto" | "hardcoded_secret" | "insecure_random" => return None,
        "redos" | "header_injection" | "ldap_injection" | "xpath_injection" => "fuzz",
        "path_traversal" | "lfi" => "traverse",
        "open_redirect" => "redirect",
        "jwt_no_verify" => "jwt",
        "cors_misconfig" => "cors",
        "host_header" | "hostheader" => "hostheader",
        "xxe" | "ssrf" => "callback",
        "mass-assignment" | "mass_assignment" | "bopla" => "bopla",
        "jwt" | "broken-auth" => "jwt",
        "cors" => "cors",
        "graphql" | "gql" => "gql",
        "race" | "business-flow" => "race",
        "timing" | "enumeration" => "timing",
        "smuggling" | "smuggle" => "smuggle",
        "headers" | "misconfiguration" => "headers",
        "discovery" => "discover",
        "injection" => "fuzz",
        "webhooks" => "sign",
        "function-level-authz" => "matrix",
        _ => return None,
    })
}
