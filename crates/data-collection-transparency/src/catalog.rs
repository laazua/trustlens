use crate::model::{DataCollectionCatalog, DataCollectionItem};
use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum CatalogError {
    #[error("invalid item")]
    InvalidItem,
    #[error("duplicate id")]
    DuplicateId,
    #[error("item not found")]
    NotFound,
}

fn valid(item: &DataCollectionItem) -> bool {
    let ok = |s: &str| !s.trim().is_empty();
    ok(&item.id)
        && ok(&item.data_type)
        && ok(&item.purpose)
        && item.note.as_deref().map(ok).unwrap_or(true)
}

impl DataCollectionCatalog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn list(&self) -> &[DataCollectionItem] {
        &self.items
    }

    pub fn add(&mut self, item: DataCollectionItem) -> Result<(), CatalogError> {
        if !valid(&item) {
            return Err(CatalogError::InvalidItem);
        }
        if self.items.iter().any(|i| i.id == item.id) {
            return Err(CatalogError::DuplicateId);
        }
        self.items.push(item);
        Ok(())
    }

    pub fn update(&mut self, item: DataCollectionItem) -> Result<(), CatalogError> {
        if !valid(&item) {
            return Err(CatalogError::InvalidItem);
        }
        let Some(existing) = self.items.iter_mut().find(|i| i.id == item.id) else {
            return Err(CatalogError::NotFound);
        };
        *existing = item;
        Ok(())
    }

    pub fn remove(&mut self, id: &str) -> Result<(), CatalogError> {
        let before = self.items.len();
        self.items.retain(|i| i.id != id);
        if self.items.len() == before {
            return Err(CatalogError::NotFound);
        }
        Ok(())
    }
}
