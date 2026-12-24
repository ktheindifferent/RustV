// SPDX-License-Identifier: GPL-3.0-only
//! File handles share an open state. Callback handles are weak so returning a
//! copy or cancelling the callback cannot keep the file or staged output alive.
use std::sync::{Arc, Mutex, Weak};

type Shared<T> = Arc<Mutex<Option<T>>>;

pub(super) enum Handle<T> {
    Owner(Shared<T>),
    Scoped(Weak<Mutex<Option<T>>>, Weak<()>),
}

impl<T> Clone for Handle<T> {
    fn clone(&self) -> Self {
        match self {
            Self::Owner(state) => Self::Owner(state.clone()),
            Self::Scoped(state, lifetime) => Self::Scoped(state.clone(), lifetime.clone()),
        }
    }
}

impl<T> Handle<T> {
    pub(super) fn new(value: T) -> Self {
        Self::Owner(Arc::new(Mutex::new(Some(value))))
    }

    pub(super) fn scoped(&self, lifetime: &Arc<()>) -> Self {
        let Self::Owner(state) = self else {
            unreachable!("scope starts with a fresh owner")
        };
        Self::Scoped(Arc::downgrade(state), Arc::downgrade(lifetime))
    }

    pub(super) fn state(&self, closed: &str) -> Result<Shared<T>, String> {
        match self {
            Self::Owner(state) => Ok(state.clone()),
            // An in-flight operation may still hold the state after the
            // scope ends. The separate token prevents starting another.
            Self::Scoped(state, lifetime) => {
                let state = state.upgrade().ok_or(closed)?;
                lifetime.upgrade().ok_or(closed)?;
                Ok(state)
            }
        }
    }

    pub(super) fn take(&self) -> Result<Option<T>, String> {
        let Self::Owner(state) = self else {
            return Err("only the enclosing I/O scope can close this handle".into());
        };
        Ok(state.lock().map_err(|e| e.to_string())?.take())
    }
}

// A callback can consume its captures and return a value that is not Clone.
// RustV selects the lifetime of the scope and its final operation. Keep the
// Rust result here until cleanup has succeeded. A named action lets the
// compiler prove Send for a sendable callback suspended inside the scope.
pub(super) struct Loan<F, T, H> {
    pub run: Option<F>,
    pub result: Option<T>,
    pub lend: fn(H, &Arc<()>) -> H,
}

impl<F, T, H> rustv_std::RvAction<(H,), Result<(), String>> for Loan<F, T, H>
where
    F: AsyncFnOnce(H) -> Result<T, String>,
{
    async fn rv_invoke(&mut self, (owner,): (H,)) -> Result<(), String> {
        let lifetime = Arc::new(());
        let handle = (self.lend)(owner, &lifetime);
        let run = self.run.take().expect("one I/O callback");
        self.result = Some(run(handle).await?);
        Ok(())
    }
}
