use dashmap::DashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CbState {
    Closed,
    Open { until: Instant },
    HalfOpen,
}

#[derive(Debug)]
struct CircuitBreaker {
    state: CbState,
    failure_count: u32,
    failure_threshold: u32,
    reset_timeout: Duration,
}

impl CircuitBreaker {
    fn new(failure_threshold: u32, reset_timeout: Duration) -> Self {
        Self {
            state: CbState::Closed,
            failure_count: 0,
            failure_threshold,
            reset_timeout,
        }
    }

    fn is_allowed(&mut self) -> bool {
        match &self.state {
            CbState::Closed => true,
            CbState::HalfOpen => true,
            CbState::Open { until } => {
                if Instant::now() >= *until {
                    self.state = CbState::HalfOpen;
                    true
                } else {
                    false
                }
            }
        }
    }

    fn record_success(&mut self) {
        self.failure_count = 0;
        self.state = CbState::Closed;
    }

    fn record_failure(&mut self) {
        self.failure_count += 1;
        if self.failure_count >= self.failure_threshold {
            self.state = CbState::Open {
                until: Instant::now() + self.reset_timeout,
            };
        }
    }
}

// ── Registry ──────────────────────────────────────────────────────────────────

pub struct CircuitBreakerRegistry {
    breakers: DashMap<String, Arc<Mutex<CircuitBreaker>>>,
    failure_threshold: u32,
    reset_timeout: Duration,
}

impl CircuitBreakerRegistry {
    pub fn new(failure_threshold: u32, reset_timeout_secs: u64) -> Self {
        Self {
            breakers: DashMap::new(),
            failure_threshold,
            reset_timeout: Duration::from_secs(reset_timeout_secs),
        }
    }

    fn get_or_create(&self, key: &str) -> Arc<Mutex<CircuitBreaker>> {
        self.breakers
            .entry(key.to_string())
            .or_insert_with(|| {
                Arc::new(Mutex::new(CircuitBreaker::new(
                    self.failure_threshold,
                    self.reset_timeout,
                )))
            })
            .clone()
    }

    pub async fn is_allowed(&self, provider: &str) -> bool {
        let cb = self.get_or_create(provider);
        let mut guard = cb.lock().await;
        guard.is_allowed()
    }

    pub async fn record_success(&self, provider: &str) {
        let cb = self.get_or_create(provider);
        let mut guard = cb.lock().await;
        guard.record_success();
    }

    pub async fn record_failure(&self, provider: &str) {
        let cb = self.get_or_create(provider);
        let mut guard = cb.lock().await;
        guard.record_failure();
    }

    pub async fn state(&self, provider: &str) -> CbState {
        let cb = self.get_or_create(provider);
        let guard = cb.lock().await;
        guard.state.clone()
    }
}
