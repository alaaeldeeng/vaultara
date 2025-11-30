//! Rate limiting middleware

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

/// Simple in-memory rate limiter
#[derive(Clone)]
pub struct RateLimitLayer {
    /// Maximum requests per window
    pub max_requests: u32,
    /// Time window duration
    pub window: Duration,
    /// Request counts per IP
    counts: Arc<Mutex<HashMap<String, (u32, Instant)>>>,
}

impl RateLimitLayer {
    /// Create a new rate limiter
    pub fn new(max_requests: u32, window: Duration) -> Self {
        Self {
            max_requests,
            window,
            counts: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Check if a request should be allowed
    pub async fn check(&self, key: &str) -> bool {
        let mut counts = self.counts.lock().await;
        let now = Instant::now();

        if let Some((count, window_start)) = counts.get_mut(key) {
            // Check if we're still in the same window
            if now.duration_since(*window_start) < self.window {
                if *count >= self.max_requests {
                    return false;
                }
                *count += 1;
            } else {
                // Reset window
                *count = 1;
                *window_start = now;
            }
        } else {
            counts.insert(key.to_string(), (1, now));
        }

        true
    }
}
