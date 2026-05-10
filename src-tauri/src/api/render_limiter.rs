use std::sync::{Arc, Condvar, Mutex};

const DEFAULT_MAX_CONCURRENT_RENDERS: usize = 1;

#[derive(Debug, Clone)]
pub struct RenderLimiter {
    inner: Arc<LimiterInner>,
}

#[derive(Debug)]
struct LimiterInner {
    max_concurrent: usize,
    state: Mutex<LimiterState>,
    available: Condvar,
}

#[derive(Debug, Default)]
struct LimiterState {
    active: usize,
}

#[derive(Debug)]
pub struct RenderPermit {
    inner: Arc<LimiterInner>,
}

impl Default for RenderLimiter {
    fn default() -> Self {
        Self::new(DEFAULT_MAX_CONCURRENT_RENDERS)
    }
}

impl RenderLimiter {
    pub fn new(max_concurrent: usize) -> Self {
        Self {
            inner: Arc::new(LimiterInner {
                max_concurrent: max_concurrent.max(1),
                state: Mutex::new(LimiterState::default()),
                available: Condvar::new(),
            }),
        }
    }

    pub fn acquire(&self) -> RenderPermit {
        let mut state = self.inner.state.lock().expect("渲染限流锁已损坏");
        while state.active >= self.inner.max_concurrent {
            state = self.inner.available.wait(state).expect("渲染限流锁已损坏");
        }
        state.active += 1;

        RenderPermit {
            inner: self.inner.clone(),
        }
    }

    #[cfg(test)]
    pub fn active_count(&self) -> usize {
        self.inner.state.lock().expect("渲染限流锁已损坏").active
    }

    #[cfg(test)]
    fn try_acquire_for(&self, timeout: std::time::Duration) -> Option<RenderPermit> {
        use std::time::Instant;

        let deadline = Instant::now() + timeout;
        let mut state = self.inner.state.lock().expect("渲染限流锁已损坏");

        while state.active >= self.inner.max_concurrent {
            let now = Instant::now();
            if now >= deadline {
                return None;
            }
            let remaining = deadline.saturating_duration_since(now);
            let (next_state, wait_result) = self
                .inner
                .available
                .wait_timeout(state, remaining)
                .expect("渲染限流锁已损坏");
            state = next_state;
            if wait_result.timed_out() && state.active >= self.inner.max_concurrent {
                return None;
            }
        }

        state.active += 1;
        Some(RenderPermit {
            inner: self.inner.clone(),
        })
    }
}

impl Drop for RenderPermit {
    fn drop(&mut self) {
        let mut state = self.inner.state.lock().expect("渲染限流锁已损坏");
        state.active = state.active.saturating_sub(1);
        self.inner.available.notify_one();
    }
}

#[cfg(test)]
mod tests {
    use std::{
        sync::{
            atomic::{AtomicBool, Ordering},
            Arc,
        },
        thread,
        time::Duration,
    };

    use super::*;

    #[test]
    fn default_limiter_allows_one_active_render() {
        let limiter = RenderLimiter::default();
        let permit = limiter.acquire();

        assert_eq!(limiter.active_count(), 1);
        assert!(limiter.try_acquire_for(Duration::from_millis(20)).is_none());

        drop(permit);

        assert!(limiter.try_acquire_for(Duration::from_millis(20)).is_some());
    }

    #[test]
    fn waiting_thread_continues_after_permit_drop() {
        let limiter = RenderLimiter::default();
        let permit = limiter.acquire();
        let acquired = Arc::new(AtomicBool::new(false));
        let worker_acquired = acquired.clone();
        let worker_limiter = limiter.clone();

        let handle = thread::spawn(move || {
            let _permit = worker_limiter.acquire();
            worker_acquired.store(true, Ordering::SeqCst);
        });

        thread::sleep(Duration::from_millis(20));
        assert!(!acquired.load(Ordering::SeqCst));

        drop(permit);
        handle.join().expect("等待线程应正常结束");

        assert!(acquired.load(Ordering::SeqCst));
    }
}
