use crate::error::BindingSelectionError;
use crate::model::{EgressBinding, EgressBindingsConfig};

pub trait BindingResolver {
    fn resolve(&self, id: &str) -> Result<EgressBinding, BindingSelectionError>;
}

impl BindingResolver for EgressBindingsConfig {
    fn resolve(&self, id: &str) -> Result<EgressBinding, BindingSelectionError> {
        self.validate()
            .map_err(|source| BindingSelectionError::InvalidConfig { source })?;
        match self.bindings.iter().find(|b| b.id == id) {
            Some(b) if b.enabled => Ok(b.clone()),
            Some(_) => Err(BindingSelectionError::Disabled { id: id.to_string() }),
            None => Err(BindingSelectionError::NotFound { id: id.to_string() }),
        }
    }
}
