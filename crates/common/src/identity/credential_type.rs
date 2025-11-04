use Serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CredentialType {
    Password,
    ClientSecret,
    ApiKey,
    Other(String),
}
