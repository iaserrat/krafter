pub async fn by_id(Query(q): Query<Filter>, pool: PgPool) -> String {
    let sql = format!("select * from records where id = '{}'", q.id);
    sqlx::query(&sql).fetch_all(&pool).await
}

pub async fn named(f: Query<Filter>) -> String {
    sqlx::query(&format!("{}", f.id)).await
}

pub async fn nested(Json(body): Json<Body>) {
    let items: Vec<_> = list.iter().map(|x| {
        std::process::Command::new("sh").arg(&body.cmd).spawn()
    }).collect();
}

pub fn plain() {
    sqlx::query("select 1");
}
