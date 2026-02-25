use axum::Router;

mod db;
mod handlers;
mod models;
mod routes;

use db::db::init_db;

#[tokio::main]
async fn main() {
    let pool = init_db().await;

    let app = Router::new()
        .merge(routes::boards::router())
        .merge(routes::posts::router())
        .merge(routes::threads::router())
        .with_state(pool);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:5949")
        .await
        .unwrap();
    axum::serve(listener, app).await.unwrap();
}
