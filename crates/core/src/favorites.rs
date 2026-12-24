//! Favoritos e coleções, guardados só neste computador.

use serde::Serialize;
use tensora_domain::{Repo, split_full_name};

use crate::{AppError, Launcher};

const MAX_NAME: usize = 40;

#[derive(Debug, Serialize)]
pub struct Favorite {
    pub repo: Repo,
    pub collections: Vec<i64>,
}

#[derive(Debug, Serialize)]
pub struct Collection {
    pub id: i64,
    pub name: String,
}

#[derive(Debug, Serialize)]
pub struct FavoritesView {
    pub favorites: Vec<Favorite>,
    pub collections: Vec<Collection>,
}

fn valid_name(name: &str) -> Result<&str, AppError> {
    let name = name.trim();
    match name.is_empty() || name.chars().count() > MAX_NAME {
        true => Err(AppError::unexpected("nome de coleção inválido")),
        false => Ok(name),
    }
}

impl<A> Launcher<A> {
    pub async fn favorites(&self) -> Result<FavoritesView, AppError> {
        let items = self.storage.collection_items().await?;
        let in_collections = |full_name: &str| {
            let of = items
                .iter()
                .filter(|(_, n)| n.eq_ignore_ascii_case(full_name));
            of.map(|(id, _)| *id).collect()
        };
        let favorites = self.storage.favorites().await?;
        let favorites = favorites.into_iter().filter_map(|row| {
            Some(Favorite {
                repo: serde_json::from_str(&row.repo).ok()?,
                collections: in_collections(&row.full_name),
            })
        });
        let collections = self.storage.collections().await?.into_iter();
        Ok(FavoritesView {
            favorites: favorites.collect(),
            collections: collections
                .map(|(id, name)| Collection { id, name })
                .collect(),
        })
    }

    pub async fn add_favorite(&self, repo: &Repo, now: i64) -> Result<(), AppError> {
        split_full_name(&repo.full_name)
            .ok_or_else(|| AppError::unexpected("nome de repositório inválido"))?;
        let json = serde_json::to_string(repo).map_err(AppError::unexpected)?;
        Ok(self
            .storage
            .favorite_put(&repo.full_name, &json, now)
            .await?)
    }

    pub async fn remove_favorite(&self, full_name: &str) -> Result<(), AppError> {
        Ok(self.storage.favorite_remove(full_name).await?)
    }

    pub async fn create_collection(&self, name: &str) -> Result<i64, AppError> {
        let name = valid_name(name)?;
        let id = self.storage.collection_add(name).await?;
        id.ok_or_else(|| AppError::CollectionExists { name: name.into() })
    }

    pub async fn rename_collection(&self, id: i64, name: &str) -> Result<(), AppError> {
        let name = valid_name(name)?;
        match self.storage.collection_rename(id, name).await? {
            true => Ok(()),
            false => Err(AppError::CollectionExists { name: name.into() }),
        }
    }

    pub async fn remove_collection(&self, id: i64) -> Result<(), AppError> {
        Ok(self.storage.collection_remove(id).await?)
    }

    pub async fn set_in_collection(
        &self,
        id: i64,
        full_name: &str,
        on: bool,
    ) -> Result<(), AppError> {
        Ok(self.storage.collection_set(id, full_name, on).await?)
    }
}
