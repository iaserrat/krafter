//! The triage table over changed files.
use super::Scanner;
use super::rules::Kind;
use std::collections::BTreeMap;

fn scan(path: &str, text: &str) -> Vec<super::Hit> {
    Scanner::new().scan(path, text)
}

#[test]
fn express_routes_carry_method_and_path() {
    let src = r#"
const app = express();
app.get('/api/invoices/:id', requireAuth, getInvoice);
app.delete("/api/invoices/:id", requireAdmin, deleteInvoice);
"#;
    let hits = scan("src/routes.ts", src);
    let routes: Vec<_> = hits
        .iter()
        .filter(|h| h.kind == Kind::Route)
        .map(|h| (h.method.clone().unwrap(), h.route.clone().unwrap(), h.line))
        .collect();
    assert_eq!(
        routes,
        vec![
            ("GET".into(), "/api/invoices/:id".into(), 3),
            ("DELETE".into(), "/api/invoices/:id".into(), 4),
        ]
    );
    assert!(
        hits.iter()
            .any(|h| h.kind == Kind::Guard && h.detail.contains("requireAuth"))
    );
}

#[test]
fn axum_and_actix_routes_are_read_without_a_parser() {
    let axum = r#"Router::new().route("/users/{id}", get(show)).route("/users", post(create))"#;
    let hits = scan("src/main.rs", axum);
    assert_eq!(scan("src/main.rs", axum).len(), 2, "{hits:?}");
    assert_eq!(hits[0].route.as_deref(), Some("/users/{id}"));
    assert_eq!(hits[0].method.as_deref(), Some("GET"));

    let actix = r#"#[post("/invoices")] async fn create() {}"#;
    let hits = scan("src/api.rs", actix);
    assert_eq!(hits[0].route.as_deref(), Some("/invoices"));
    assert_eq!(hits[0].method.as_deref(), Some("POST"));
}

#[test]
fn fastapi_flask_django_and_gin() {
    let py = "@app.get(\"/items/{id}\")\n@app.route('/old')\n";
    let hits = scan("api/main.py", py);
    assert_eq!(hits[0].route.as_deref(), Some("/items/{id}"));
    assert_eq!(hits[0].method.as_deref(), Some("GET"));
    assert_eq!(hits[1].route.as_deref(), Some("/old"));

    let django = "path('invoices/<int:id>/', view)\n";
    assert!(
        scan("shop/urls.py", django)
            .iter()
            .any(|h| h.kind == Kind::Route)
    );
    assert!(
        scan("shop/views.py", django).is_empty(),
        "path() is a urlconf rule only"
    );

    let go = "r.GET(\"/ping\", ping)\n";
    let hits = scan("main.go", go);
    assert_eq!(hits[0].method.as_deref(), Some("GET"));
    assert_eq!(hits[0].route.as_deref(), Some("/ping"));
}

#[test]
fn next_route_comes_from_the_file_path() {
    let src = "export async function GET(request) { return Response.json([]); }";
    let hits = scan("app/api/invoices/[id]/route.ts", src);
    assert_eq!(hits[0].route.as_deref(), Some("/api/invoices/:id"));
    assert_eq!(hits[0].method.as_deref(), Some("GET"));
}

#[test]
fn only_changed_lines_become_changes_and_ids_survive_moves() {
    let src = "app.get('/a', h);\napp.post('/b', h);\n";
    let mut hits = BTreeMap::new();
    hits.insert("src/r.ts".to_string(), scan("src/r.ts", src));
    let mut lines = BTreeMap::new();
    lines.insert("src/r.ts".to_string(), vec![2]);
    let changes = super::changed(&hits, &lines, &["src/r.ts".to_string()]);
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
    let changes2 = super::changed(&moved, &all, &["src/r.ts".to_string()]);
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
