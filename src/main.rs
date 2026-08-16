mod handlers;

use axum::{
    routing::{get, post},
    Router,
};

use handlers::{add_book, delete_book, get_book, get_books, home, update_book};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

#[derive(Clone, Serialize, Deserialize)]
pub struct Book {
    id: u32,
    title: String,
    author: String,
}

pub type BookStore = Arc<Mutex<Vec<Book>>>;

#[tokio::main]
async fn main() {
    // Simple in-memory storage
    let books: BookStore = Arc::new(Mutex::new(Vec::new()));

    let app = Router::new()
        .route("/", get(home))
        .route("/books", get(get_books).post(add_book))
        .route(
            "/books/{id}",
            get(get_book).put(update_book).delete(delete_book),
        )
        .with_state(books);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("Server running on http://127.0.0.1:3000");

    axum::serve(listener, app).await.unwrap();
}