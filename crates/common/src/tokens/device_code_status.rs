use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DeviceCodeStatus {
    Pending,
    Approved,
    Denied,
    Expired,
}