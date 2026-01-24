use std::{env, net::SocketAddr, path::PathBuf, future::pending};

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use tokio::signal;
use uuid::Uuid;

#[derive(Clone)]
struct AppState {
    db_path: PathBuf,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct Item {
    id: Uuid,
    name: String,
    notes: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct CreateItem {
    name: String,
    notes: Option<String>,
}

#[tokio::main]
async fn main() {
    let db_path = env::var("DB_PATH").unwrap_or_else(|_| "/data/items.json".to_string());
    let port: u16 = env::var("PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(8787);

    let state = AppState {
        db_path: PathBuf::from(db_path),
    };

    let app = Router::new()
        .route("/health", get(health))
        .route("/api/items", get(list_items).post(create_item))
        .route("/api/items/:id", delete(delete_item))
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .unwrap();
}

async fn shutdown_signal() {
    match signal::ctrl_c().await {
        Ok(()) => {}
        Err(_) => {
            // If subscribing to the CTRL+C signal fails in this environment,
            // park the task indefinitely so the server doesn't exit immediately.
            let _ = pending::<()>().await;
        }
    }
}

async fn health() -> impl IntoResponse {
    (StatusCode::OK, "ok")
}

async fn list_items(State(state): State<AppState>) -> Result<Json<Vec<Item>>, (StatusCode, String)> {
    let items = read_items(&state.db_path).await.map_err(internal_error)?;
    Ok(Json(items))
}

async fn create_item(
    State(state): State<AppState>,
    Json(payload): Json<CreateItem>,
) -> Result<Json<Item>, (StatusCode, String)> {
    if payload.name.trim().is_empty() {
        return Err((StatusCode::BAD_REQUEST, "name is required".to_string()));
    }

    let mut items = read_items(&state.db_path).await.map_err(internal_error)?;
    let item = Item {
        id: Uuid::new_v4(),
        name: payload.name,
        notes: payload.notes,
    };
    items.push(item.clone());
    write_items(&state.db_path, &items).await.map_err(internal_error)?;

    Ok(Json(item))
}

async fn delete_item(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, (StatusCode, String)> {
    let mut items = read_items(&state.db_path).await.map_err(internal_error)?;
    let before = items.len();
    items.retain(|i| i.id != id);

    if items.len() == before {
        return Err((StatusCode::NOT_FOUND, "not found".to_string()));
    }

    write_items(&state.db_path, &items).await.map_err(internal_error)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn read_items(path: &PathBuf) -> anyhow::Result<Vec<Item>> {
    let parent = path.parent().unwrap_or_else(|| std::path::Path::new("/"));
    tokio::fs::create_dir_all(parent).await?;

    match tokio::fs::read_to_string(path).await {
        Ok(contents) => {
            let items = serde_json::from_str::<Vec<Item>>(&contents).unwrap_or_default();
            Ok(items)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(e.into()),
    }
}

async fn write_items(path: &PathBuf, items: &[Item]) -> anyhow::Result<()> {
    let tmp = path.with_extension("json.tmp");
    let data = serde_json::to_string_pretty(items)?;
    tokio::fs::write(&tmp, data).await?;
    tokio::fs::rename(&tmp, path).await?;
    Ok(())
}

fn internal_error(err: anyhow::Error) -> (StatusCode, String) {
    (StatusCode::INTERNAL_SERVER_ERROR, err.to_string())
}
