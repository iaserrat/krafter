use super::*;

#[test]
fn only_changed_lines_become_changes_and_ids_survive_moves() {
    let src = "app.get('/a', h);\napp.post('/b', h);\n";
    let mut hits = BTreeMap::new();
    hits.insert("src/r.ts".to_string(), scan("src/r.ts", src));
    let mut lines = BTreeMap::new();
    lines.insert("src/r.ts".to_string(), vec![2]);
    let changes = classify::changed(&hits, &lines, &["src/r.ts".to_string()]);
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0].route.as_deref(), Some("/b"));
    assert!(changes[0].id.starts_with("r-") && changes[0].id.len() == 12);

    // Same route, different line: the id is a function of the symbol, not the line.
    let mut moved = BTreeMap::new();
    moved.insert(
        "src/r.ts".to_string(),
        scan("src/r.ts", "\n\napp.post('/b', h);\n"),
    );
    let mut all = BTreeMap::new();
    all.insert("src/r.ts".to_string(), vec![3]);
    let changes2 = classify::changed(&moved, &all, &["src/r.ts".to_string()]);
    assert_eq!(changes2[0].id, changes[0].id);
}

#[test]
fn unsupported_languages_are_not_silently_measured() {
    assert!(crate::cmd::triage::rules::language_for("README.md").is_none());
    assert!(crate::cmd::triage::rules::language_for("web/App.swift").is_none());
    assert!(crate::cmd::triage::rules::language_for("src/main.rs").is_some());
}

#[test]
fn php_routes_from_laravel_symfony_slim_and_wordpress() {
    let laravel = "Route::get('/invoices/{id}', [C::class, 'show'])->middleware('auth');\nRoute::post('/invoices', [C::class, 'store']);";
    let hits = scan("routes/web.php", laravel);
    let routes: Vec<_> = hits
        .iter()
        .filter(|h| h.kind == Kind::Route)
        .map(|h| (h.method.clone(), h.route.clone(), h.framework))
        .collect();
    assert_eq!(
        routes,
        vec![
            (Some("GET".into()), Some("/invoices/{id}".into()), "laravel"),
            (Some("POST".into()), Some("/invoices".into()), "laravel"),
        ]
    );
    assert!(
        hits.iter()
            .any(|h| h.kind == Kind::Guard && h.detail.contains("middleware"))
    );

    let symfony = "#[Route('/api/orders', methods: ['GET'])]";
    assert_eq!(
        scan("src/Controller/OrderController.php", symfony)[0]
            .route
            .as_deref(),
        Some("/api/orders")
    );

    let slim = "$app->delete('/orders/{id}', 'deleteOrder');";
    let hits = scan("public/index.php", slim);
    assert_eq!(hits[0].route.as_deref(), Some("/orders/{id}"));
    assert_eq!(hits[0].method.as_deref(), Some("DELETE"));

    let wp = "register_rest_route('shop/v1', '/orders/(?P<id>\\d+)', ['methods' => 'GET']);\nadd_action('wp_ajax_export', 'export_csv');";
    let hits = scan("includes/rest.php", wp);
    let routes: Vec<_> = hits
        .iter()
        .filter(|h| h.kind == Kind::Route)
        .map(|h| h.route.clone().unwrap())
        .collect();
    assert!(routes.iter().any(|r| r.contains("orders")), "{routes:?}");
    assert!(
        routes.iter().any(|r| r.contains("wp_ajax_export")),
        "{routes:?}"
    );
}
