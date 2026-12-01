use sqlx::SqlitePool;

use crate::db::StorageError;
use crate::domain::WebUrl;

use super::domain::{Wish, WishId};

/// Persists wishlist items.
#[derive(Clone)]
pub struct WishRepository {
    pool: SqlitePool,
}

impl WishRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list(&self) -> Result<Vec<Wish>, StorageError> {
        sqlx::query_as!(
            Wish,
            "SELECT id AS `id: WishId`, title, url, notes FROM wishes WHERE deleted_at IS NULL ORDER BY id DESC",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(Into::into)
    }

    pub async fn get(&self, id: WishId) -> Result<Option<Wish>, StorageError> {
        sqlx::query_as!(
            Wish,
            "SELECT id AS `id: WishId`, title, url, notes FROM wishes WHERE id = ? AND deleted_at IS NULL",
            id.0,
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(Into::into)
    }

    pub async fn update(
        &self,
        id: WishId,
        title: &str,
        url: Option<&WebUrl>,
        notes: Option<&str>,
    ) -> Result<bool, StorageError> {
        let url = url.map(WebUrl::as_str);
        let result = sqlx::query!(
            "UPDATE wishes SET title = ?, url = ?, notes = ? WHERE id = ? AND deleted_at IS NULL",
            title,
            url,
            notes,
            id.0,
        )
        .execute(&self.pool)
        .await?;
        Ok(result.rows_affected() > 0)
    }

    pub async fn create(
        &self,
        title: &str,
        url: Option<&WebUrl>,
        notes: Option<&str>,
    ) -> Result<Wish, StorageError> {
        let url = url.map(WebUrl::as_str);
        let result = sqlx::query!(
            "INSERT INTO wishes (title, url, notes) VALUES (?, ?, ?)",
            title,
            url,
            notes,
        )
        .execute(&self.pool)
        .await?;
        Ok(Wish {
            id: WishId(result.last_insert_rowid()),
            title: title.into(),
            url: url.map(Into::into),
            notes: notes.map(Into::into),
        })
    }

    pub async fn delete(&self, id: WishId) -> Result<(), StorageError> {
        sqlx::query!(
            "UPDATE wishes SET deleted_at = CURRENT_TIMESTAMP WHERE id = ? AND deleted_at IS NULL",
            id.0
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}

