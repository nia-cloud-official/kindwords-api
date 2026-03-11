use axum::{Json, Router, routing::get};
use candybase::*;
use random_number::random;
use serde_json::json;
use std::collections::HashMap;
use tracing::Value as OtherValue;

#[tokio::main]
async fn main() {
    // build our application with a single route
    // our router
    let app = Router::new()
        .route("/", get(root))
        .route("/motivate", get(motivate));
      let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

// which calls one of these handlers
async fn root() {
    motivate();
}

async fn motivate() -> Json<Vec<HashMap<String, String>>> {
    let conn = candy_connect("127.0.0.1", "root", "", "motive").unwrap();
    let picked_id: i32 = random!(1..=1000);
    let query = format!("SELECT * FROM message WHERE id = {picked_id}");
    let res = candy_query(&conn, &query).unwrap();
    let message = candy_fetch_all(res).unwrap();
    Json(message)
}
