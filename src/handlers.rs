use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};

use crate::{Book, BookStore};

// Home route
pub async fn home() -> &'static str {
    "Book Library API"
}

// GET /books
pub async fn get_books(State(books): State<BookStore>) -> Json<Vec<Book>> {
    let books = books.lock().unwrap();

    Json(books.clone())
}

// GET /books/:id
pub async fn get_book(
    Path(id): Path<u32>,
    State(books): State<BookStore>,
) -> Result<Json<Book>, StatusCode> {
    let books = books.lock().unwrap();

    let book = books.iter().find(|book| book.id == id);

    match book {
        Some(book) => Ok(Json(book.clone())),
        None => Err(StatusCode::NOT_FOUND),
    }
}

// POST /books
pub async fn add_book(
    State(books): State<BookStore>,
    Json(mut book): Json<Book>,
) -> (StatusCode, Json<Book>) {
    let mut books = books.lock().unwrap();

    // Give the book an ID automatically
    book.id = books.len() as u32 + 1;

    books.push(book.clone());

    (StatusCode::CREATED, Json(book))
}

// PUT /books/:id
pub async fn update_book(
    Path(id): Path<u32>,
    State(books): State<BookStore>,
    Json(new_book): Json<Book>,
) -> Result<Json<Book>, StatusCode> {
    let mut books = books.lock().unwrap();

    let book = books.iter_mut().find(|book| book.id == id);

    match book {
        Some(book) => {
            book.title = new_book.title;
            book.author = new_book.author;

            Ok(Json(book.clone()))
        }

        None => Err(StatusCode::NOT_FOUND),
    }
}

// DELETE /books/:id
pub async fn delete_book(
    Path(id): Path<u32>,
    State(books): State<BookStore>,
) -> StatusCode {
    let mut books = books.lock().unwrap();

    let old_length = books.len();

    books.retain(|book| book.id != id);

    if books.len() < old_length {
        StatusCode::NO_CONTENT
    } else {
        StatusCode::NOT_FOUND
    }
}
