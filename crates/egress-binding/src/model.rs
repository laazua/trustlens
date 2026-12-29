use crate::error::BindingConfigError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EgressBinding {
    pub id: String,
    pub kind: EgressKind,
    pub endpoint: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EgressKind {
    HttpProxy,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EgressBindingsConfig {
    pub bindings: Vec<EgressBinding>,
}

impl EgressBindingsConfig {
    pub fn validate(&self) -> Result<(), BindingConfigError> {
        crate::validate::validate_config(self)
    }

    pub fn bindings(&self) -> &[EgressBinding] {
        &self.bindings
    }
}
