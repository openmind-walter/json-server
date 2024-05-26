mod config;
use std::path::Path;
// use axum::extract::Path;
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
use std::sync::Arc;
use tokio::fs;
use tokio::fs::DirEntry;
use tokio_stream::StreamExt;
use tower_http::cors::{AllowOrigin, CorsLayer};

use handlebars::Handlebars;
use http::StatusCode;
use std::net::SocketAddr;
use tokio_stream::wrappers::ReadDirStream;

pub struct AppState {
    env: Config,
}

async fn list_responses(State(app_state): State<Arc<AppState>>) -> impl IntoResponse {
    // Define the directory to search
    let dir_path = &app_state.env.json_dir; // Replace with the directory you want to search
                                            // Read the directory contents
    match fs::read_dir(dir_path).await {
        Ok(read_dir) => {
            // Wrap the read_dir stream to handle it asynchronously
            let mut files = Vec::new();
            let mut dir_stream = ReadDirStream::new(read_dir);

            // Iterate over the directory entries
            while let Some(entry) = dir_stream.next().await {
                match entry {
                    Ok(entry) => {
                        if let Ok(file_type) = entry.file_type().await {
                            if file_type.is_file() {
                                if let Some(file_name) = entry.file_name().to_str() {
                                    if file_name.ends_with(".response") {
                                        if let Some(stem) = Path::new(file_name).file_stem() {
                                            if let Some(stem_str) = stem.to_str() {
                                                files.push(stem_str.to_string());
                                            }
                                        }
                                    }
                                    // if file_name.ends_with(".response") {
                                    //     files.push(file_name.to_string());
                                    // }
                                }
                            }
                        }
                    }
                    Err(e) => {
                        // Handle the error if needed
                        eprintln!("Error reading directory entry: {:?}", e);
                    }
                }
            }

            // Respond with the list of .txt files
            Json(json!({ "paths": files })).into_response()
        }
        Err(e) => {
            // Handle the error if the directory could not be read
            eprintln!("Error reading directory: {:?}", e);
            (
                axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": "Failed to read directory" })),
            )
                .into_response()
        }
    }
}

async fn serve_file_with_body(
    State(app_state): State<Arc<AppState>>,
    axum::extract::Path(endpoint): axum::extract::Path<String>,
    Query(query_params): Query<HashMap<String, String>>,
    body: Option<Json<Value>>,
) -> impl IntoResponse {
    let file_path = format!("{}/{}.response", app_state.env.json_dir, endpoint);
    println!("[file] {}", file_path);
    let handlebars = Handlebars::new();
    let mut all_params: HashMap<String, String> = HashMap::new();
    all_params.extend(query_params.clone());
    match fs::read_to_string(&file_path).await {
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
        .route("/paths", get(list_responses))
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
