use axum::{extract::State, routing::get, Json, Router};
use shared::{Item, NuevoItem};
use sqlx::{sqlite::SqlitePoolOptions, FromRow, SqlitePool};

#[derive(FromRow)]
struct ItemFila {
    id: i64,
    titulo: String,
    completado: bool,
}

#[tokio::main]
async fn main() {
    // Crea el archivo kiosko.db automáticamente si no existe
    let pool = SqlitePoolOptions::new()
        .connect("sqlite:kiosko.db?mode=rwc")
        .await
        .expect("No se pudo conectar a SQLite");

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS items (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            titulo TEXT NOT NULL,
            completado BOOLEAN NOT NULL DEFAULT 0
        )",
    )
    .execute(&pool)
    .await
    .expect("Error al crear la tabla");

    let app = Router::new()
        .route("/items", get(listar_items).post(crear_item))
        .with_state(pool);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("No se pudo ocupar el puerto 3000");

    println!("API del Kiosko corriendo en http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}

async fn listar_items(State(pool): State<SqlitePool>) -> Json<Vec<Item>> {
    let filas = sqlx::query_as::<_, ItemFila>("SELECT id, titulo, completado FROM items")
        .fetch_all(&pool)
        .await
        .unwrap_or_default();

    let items = filas
        .into_iter()
        .map(|f| Item {
            id: f.id,
            titulo: f.titulo,
            completado: f.completado,
        })
        .collect();

    Json(items)
}

async fn crear_item(
    State(pool): State<SqlitePool>,
    Json(payload): Json<NuevoItem>,
) -> Json<Item> {
    let resultado = sqlx::query("INSERT INTO items (titulo) VALUES (?)")
        .bind(&payload.titulo)
        .execute(&pool)
        .await
        .expect("Error al insertar item");

    Json(Item {
        id: resultado.last_insert_rowid(),
        titulo: payload.titulo,
        completado: false,
    })
}