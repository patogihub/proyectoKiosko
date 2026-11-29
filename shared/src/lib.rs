use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Item {
    pub id: i64,
    pub titulo: String,
    pub completado: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NuevoItem {
    pub titulo: String,
}