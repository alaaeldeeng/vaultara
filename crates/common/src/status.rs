use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Status {
    Activate,
    Inactive,
    Suspended,
    Pending,
    Deleted,
}
