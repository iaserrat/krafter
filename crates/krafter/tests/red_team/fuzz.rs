mod common;

#[test]
fn fuzz_state_resume_folds_prior_corpus() {
    let port = common::start_server();
    let cfg = common::write_config(port);
    let state = std::env::temp_dir().join(format!("rtk_state_{port}.json"));
    let _ = std::fs::remove_file(&state);
    let st = state.to_str().unwrap();
    let v1 = common::run_red_team_mutating(
        &cfg,
        &[
            "fuzz",
            "--mutate",
            "--url",
            "/records/{FUZZ}",
            "--seed",
            "1",
            "--max-exec",
            "150",
            "--state",
            st,
        ],
    );
    assert!(state.exists(), "state file should be written");
    let c1 = v1["stats"]["corpus_size"].as_u64().unwrap();
    let v2 = common::run_red_team_mutating(
        &cfg,
        &[
            "fuzz",
            "--mutate",
            "--url",
            "/records/{FUZZ}",
            "--seed",
            "2",
            "--max-exec",
            "150",
            "--state",
            st,
        ],
    );
    let c2 = v2["stats"]["corpus_size"].as_u64().unwrap();
    assert!(
        c2 >= c1,
        "resume should fold prior corpus: run1={c1} run2={c2}"
    );
    let _ = std::fs::remove_file(&state);
}

// --match-substr is the PROVEN path for traversal and SSTI. The marker must be in
// the payload's response, absent from the baseline, and absent from the payload itself.
#[test]
fn fuzz_match_substr_proves_only_a_marker_the_payload_and_baseline_lack() {
    let port = common::start_server();
    let cfg = common::write_config(port);
    let fuzz = |url: &str, words: &str, marker: &str| {
        let wordlist = std::env::temp_dir().join(format!("rtk_wl_{port}_{marker}.txt"));
        std::fs::write(&wordlist, words).unwrap();
        let wl = wordlist.to_str().unwrap();
        let v = common::run_red_team(
            &cfg,
            &[
                "fuzz",
                "--url",
                url,
                "--wordlist",
                wl,
                "--match-substr",
                marker,
            ],
        );
        let _ = std::fs::remove_file(&wordlist);
        v
    };

    // /calc evaluates {{1337*3}} to 4011, which the payload does not contain.
    let proven = fuzz("/calc?expr={FUZZ}", "{{1337*3}}\n", "4011");
    assert_eq!(proven["status"], "PROVEN", "{proven}");

    // /echo reflects the payload: a marker inside the payload is reflection, not proof.
    let reflected = fuzz("/echo?debug={FUZZ}", "rtkmarker42\n", "rtkmarker42");
    assert_ne!(reflected["status"], "PROVEN", "{reflected}");
    assert_eq!(reflected["status"], "COULD-NOT-REPRODUCE", "{reflected}");

    // "mode" is in every /echo response, baseline included, so it is subtracted.
    let cleared = fuzz("/echo?debug={FUZZ}", "rtkmarker42\n", "mode");
    assert_eq!(cleared["status"], "COULD-NOT-REPRODUCE", "{cleared}");
}
