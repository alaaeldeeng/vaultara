use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IdentityProviderType {
    Oidc,
    Saml,
    Ldap,
    Other(String),
}
