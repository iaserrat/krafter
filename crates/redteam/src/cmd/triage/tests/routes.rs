use super::*;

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
