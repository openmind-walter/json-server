mod config;
use axum::extract::Path;
use axum::extract::Query;
use axum::extract::State;
use axum::http::{
    header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE},
    Method,
};
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::Json;
use axum::Router;
use config::Config;
use dotenv::dotenv;
use http::HeaderValue;
use serde_json::json;
use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use std::sync::Arc;
use tower_http::cors::{AllowOrigin, CorsLayer};

use handlebars::Handlebars;
use http::StatusCode;
use std::net::SocketAddr;

pub struct AppState {
    env: Config,
}

async fn serve_file_with_body(
    State(app_state): State<Arc<AppState>>,
    Path(endpoint): Path<String>,
    Query(query_params): Query<HashMap<String, String>>,
    body: Option<Json<Value>>,
) -> impl IntoResponse {
    let file_path = format!("{}/{}.response", app_state.env.json_dir, endpoint);
    println!("[file] {}", file_path);
    let handlebars = Handlebars::new();
    let mut all_params: HashMap<String, String> = HashMap::new();
    all_params.extend(query_params.clone());
    match fs::read_to_string(&file_path) {
        Ok(file_content) => {
            if let Some(Json(ref body)) = body {
                if let Value::Object(map) = body {
                    for (key, value) in map {
                        all_params.insert(key.to_string(), value.to_string());
                    }
                }
            }
            match handlebars.render_template(&file_content, &all_params) {
                Ok(rendered_content) => {
                    if all_params.contains_key("debug") {
                        let response_body = json!({
                                "results": rendered_content,
                                "query_params": &query_params,
                                "body": *body.unwrap_or_default(),
                        });
                        return (StatusCode::OK, Json(response_body)).into_response();
                    }
                    return (StatusCode::OK, rendered_content).into_response();
                }
                Err(err) => (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({"error": err.to_string()})),
                )
                    .into_response(),
            }
        }
        Err(_) => (
            StatusCode::NOT_FOUND,
            Json(json!({"error": "File not found", "file": file_path})),
        )
            .into_response(),
    }
    // }    match fs::read_to_string(&file_path) {
    //         Ok(file_content) => {
    //             let response_body = json!({
    //                 "results": file_content,
    //                 "query_params": query_params,
    //                 "body": *body.unwrap_or_default(),
    //             });
    //             (StatusCode::OK, Json(response_body)).into_response()
    //         }
    //         Err(_) => (StatusCode::NOT_FOUND, Json(json!({"error": file_path}))).into_response(),
    //     }
}

#[tokio::main]
async fn main() {
    dotenv().ok();

    let config = Config::init();
    println!("Config {:?}", config);
    let app_state = Arc::new(AppState {
        env: config.clone(),
    });

    tracing_subscriber::fmt().with_target(true).compact().init();

    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::list([
            "http://localhost:4200".parse::<HeaderValue>().unwrap(),
            "http://localhost".parse::<HeaderValue>().unwrap(),
            "https://admin.aggregator.club"
                .parse::<HeaderValue>()
                .unwrap(),
            "https://mobile.aggregator.club"
                .parse::<HeaderValue>()
                .unwrap(),
            "https://deskttop.aggregator.club"
                .parse::<HeaderValue>()
                .unwrap(),
        ]))
        .allow_credentials(true) // Allow credentials
        .allow_methods([Method::GET, Method::POST])
        .allow_headers([AUTHORIZATION, ACCEPT, CONTENT_TYPE]);

    let app = Router::new()
        .route("/:endpoint", get(serve_file_with_body))
        .route("/:endpoint", post(serve_file_with_body))
        .with_state(app_state)
        .layer(cors);

    println!("Curl Test is in test.sh");

    let ip_address = "0.0.0.0";
    let port = config.server_port;

    // Create a SocketAddr object
    let addr: SocketAddr = format!("{}:{}", ip_address, port)
        .parse()
        .expect("Invalid address format");

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    tracing::debug!("listening on {:?}", listener);
    println!("🚀 Server {}", addr);
    axum::serve(listener, app).await.unwrap()
}
