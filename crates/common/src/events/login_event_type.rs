use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LoginEventType {
    Login,
    Logout,
    MfaChallenge,
    MfaSuccess,
    MfaFailure,
    FailedLogin
}
