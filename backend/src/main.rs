use axum::{
    extract::Multipart,
    http::StatusCode,
    routing::{get, post},
    Json,
    Router,
};
use serde_json::{json, Value};
use std::{
    fs,
    path::Path,
    sync::{Arc, Mutex},
};

type SharedResults = Arc<Mutex<Option<Value>>>;

// Health API
async fn health() -> Json<Value> {
    Json(json!({
        "status": "healthy",
        "message": "CSV Analyzer backend is running"
    }))
}

// Upload CSV API
async fn upload(mut multipart: Multipart) -> Result<Json<Value>, (StatusCode, String)> {
    fs::create_dir_all("uploads")
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?
    {
        let filename = field
            .file_name()
            .unwrap_or("uploaded.csv")
            .to_string();

        if !filename.to_lowercase().ends_with(".csv") {
            return Err((
                StatusCode::BAD_REQUEST,
                "Only CSV files are allowed".to_string(),
            ));
        }

        let data = field
            .bytes()
            .await
            .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;

        let path = Path::new("uploads").join("uploaded.csv");

        fs::write(&path, &data)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

        return Ok(Json(json!({
            "message": "CSV uploaded successfully",
            "filename": filename,
            "size_bytes": data.len()
        })));
    }

    Err((
        StatusCode::BAD_REQUEST,
        "No file provided".to_string(),
    ))
}

// Analyze CSV API
async fn analyze(
    results: axum::extract::State<SharedResults>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let content = fs::read_to_string("uploads/uploaded.csv")
        .map_err(|_| (
            StatusCode::NOT_FOUND,
            "Upload a CSV file first".to_string(),
        ))?;

    let mut lines = content.lines();

    let header = lines.next()
        .ok_or((
            StatusCode::BAD_REQUEST,
            "CSV file is empty".to_string(),
        ))?;

    let headers: Vec<&str> = header.split(',').collect();
    let mut row_count = 0;
    let mut rows = Vec::new();

    for line in lines {
        if line.trim().is_empty() {
            continue;
        }

        row_count += 1;
        rows.push(line.to_string());
    }

    let mut seen = std::collections::HashSet::new();
    let mut duplicate_count = 0;

    for row in &rows {
        if !seen.insert(row) {
            duplicate_count += 1;
        }
    }

    let result = json!({
        "total_rows": row_count,
        "total_columns": headers.len(),
        "columns": headers,
        "duplicate_rows": duplicate_count,
        "unique_rows": row_count - duplicate_count
    });

    *results.lock().unwrap() = Some(result.clone());

    Ok(Json(result))
}

// Get analysis results API
async fn get_results(
    results: axum::extract::State<SharedResults>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let stored = results.lock().unwrap();

    match &*stored {
        Some(result) => Ok(Json(result.clone())),
        None => Err((
            StatusCode::NOT_FOUND,
            "No analysis results available".to_string(),
        )),
    }
}

// Application entry point
#[tokio::main]
async fn main() {
    let results: SharedResults = Arc::new(Mutex::new(None));

    let app = Router::new()
        .route("/api/health", get(health))
        .route("/api/upload", post(upload))
        .route("/api/analyze", post(analyze))
        .route("/api/results", get(get_results))
        .with_state(results);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8000")
        .await
        .unwrap();

    println!("Server running at http://127.0.0.1:8000");

    axum::serve(listener, app)
        .await
        .unwrap();
}