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

// --match-substr is the PROVEN path for traversal and SSTI. The marker must be
// in the payload's response AND absent from the baseline: a page that already
// shows it proves nothing.
#[test]
fn fuzz_match_substr_proves_only_a_marker_the_baseline_lacks() {
    let port = common::start_server();
    let cfg = common::write_config(port);
    let wordlist = std::env::temp_dir().join(format!("rtk_wl_{port}.txt"));
    std::fs::write(&wordlist, "rtkmarker42\n").unwrap();
    let wl = wordlist.to_str().unwrap();

    // /echo?debug=X reflects X. Payload "rtkmarker42" appears only with the payload.
    let proven = common::run_red_team(
        &cfg,
        &[
            "fuzz",
            "--url",
            "/echo?debug={FUZZ}",
            "--wordlist",
            wl,
            "--match-substr",
            "rtkmarker42",
        ],
    );
    assert_eq!(proven["status"], "PROVEN", "{proven}");

    // "mode" is in every /echo response, baseline included, so it is subtracted.
    let cleared = common::run_red_team(
        &cfg,
        &[
            "fuzz",
            "--url",
            "/echo?debug={FUZZ}",
            "--wordlist",
            wl,
            "--match-substr",
            "mode",
        ],
    );
    assert_eq!(cleared["status"], "COULD-NOT-REPRODUCE", "{cleared}");
    let _ = std::fs::remove_file(&wordlist);
}
