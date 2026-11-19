use super::*;

#[test]
fn a_zero_major_breaking_change_needs_a_minor_bump() {
    let pkg = Package {
        kind: LIBRARY,
        name: "tally".into(),
        manifest: Some("Cargo.toml".into()),
        tool: "cargo",
        published: true,
        base_version: Some("0.4.2".into()),
        head_version: Some("0.4.2".into()),
        entry_points: Vec::new(),
    };
    let check = version_check(&pkg, "major");
    assert_eq!(check["required_bump"], "major");
    assert_eq!(check["declared_bump"], "none");
    assert_eq!(check["status"], INSUFFICIENT);
}

#[test]
fn a_covered_bump_passes_and_services_are_not_applicable() {
    let mut pkg = Package {
        kind: LIBRARY,
        name: "tally".into(),
        manifest: Some("Cargo.toml".into()),
        tool: "cargo",
        published: true,
        base_version: Some("1.2.0".into()),
        head_version: Some("2.0.0".into()),
        entry_points: Vec::new(),
    };
    assert_eq!(version_check(&pkg, "major")["status"], OK);
    pkg.kind = SERVICE;
    assert_eq!(version_check(&pkg, "major")["status"], NOT_APPLICABLE);
}

#[test]
fn bumps_are_read_from_the_numbers() {
    assert_eq!(bump(Some("1.2.3"), Some("2.0.0")), "major");
    assert_eq!(bump(Some("1.2.3"), Some("1.3.0")), "minor");
    assert_eq!(bump(Some("1.2.3"), Some("1.2.4")), "patch");
    assert_eq!(bump(Some("1.2.3"), Some("1.2.3")), "none");
    assert_eq!(bump(None, Some("1.2.3")), "none");
}
