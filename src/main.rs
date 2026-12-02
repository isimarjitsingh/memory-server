use axum::{
    extract::{Query, State},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    sync::{Arc, Mutex},
};

#[derive(Serialize, Deserialize, Clone)]
struct Memory {
    id: u64,
    text: String,
}

#[derive(Deserialize)]
struct NewMemory {
    text: String,
}

#[derive(Deserialize)]
struct SearchParams {
    q: String,
}

type Store = Arc<Mutex<Vec<Memory>>>;
const FILE: &str = "memories.json";

fn save(memories: &Vec<Memory>) {
    if let Ok(json) = serde_json::to_string_pretty(memories) {
        let _ = fs::write(FILE, json);
    }
}

async fn add_memory(State(store): State<Store>, Json(body): Json<NewMemory>) -> Json<Memory> {
    let mut memories = store.lock().unwrap();
    let id = memories.last().map(|m| m.id + 1).unwrap_or(1);
    let memory = Memory { id, text: body.text };
    memories.push(memory.clone());
    save(&memories);
    Json(memory)
}

async fn list_memories(State(store): State<Store>) -> Json<Vec<Memory>> {
    Json(store.lock().unwrap().clone())
}

async fn search_memories(
    State(store): State<Store>,
    Query(params): Query<SearchParams>,
) -> Json<Vec<Memory>> {
    let q = params.q.to_lowercase();
    let memories = store.lock().unwrap();
    Json(
        memories
            .iter()
            .filter(|m| m.text.to_lowercase().contains(&q))
            .cloned()
            .collect(),
    )
}

#[tokio::main]
async fn main() {
    let initial: Vec<Memory> = fs::read_to_string(FILE)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let store: Store = Arc::new(Mutex::new(initial));

    let app = Router::new()
        .route("/memories", post(add_memory).get(list_memories))
        .route("/search", get(search_memories))
        .with_state(store);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("Memory server running on http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}