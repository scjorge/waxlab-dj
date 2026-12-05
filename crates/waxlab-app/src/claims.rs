//! Output names being written right now (R-008). Jobs that create new files pick a free name
//! while holding the claims, so two parallel workers (or a batch and a single conversion) can
//! never choose the same output. A claim is released when dropped, whatever the outcome.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

#[derive(Default)]
pub struct Claims(Arc<Mutex<BTreeSet<PathBuf>>>);

pub struct Claim {
    path: PathBuf,
    set: Arc<Mutex<BTreeSet<PathBuf>>>,
}

impl Claim {
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for Claim {
    fn drop(&mut self) {
        self.set.lock().unwrap_or_else(|e| e.into_inner()).remove(&self.path);
    }
}

impl Claims {
    pub fn new() -> Claims {
        Claims::default()
    }

    /// Run `pick` with the claims locked (`is_claimed` tells which names are taken by a running
    /// job) and claim the name it returns
    pub fn reserve<E>(&self, pick: impl FnOnce(&dyn Fn(&Path) -> bool) -> Result<PathBuf, E>) -> Result<Claim, E> {
        let mut set = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let path = {
            let is_claimed = |p: &Path| set.contains(p);
            pick(&is_claimed)?
        };
        set.insert(path.clone());
        Ok(Claim {
            path,
            set: self.0.clone(),
        })
    }

    pub fn is_claimed(&self, p: &Path) -> bool {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).contains(p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claimed_names_are_taken_until_released() {
        let c = Claims::new();
        let a = c
            .reserve::<()>(|_| Ok(PathBuf::from("/o/a.mp3")))
            .unwrap_or_else(|_| unreachable!());
        assert!(c.is_claimed(Path::new("/o/a.mp3")));
        let b = c
            .reserve::<()>(|taken| {
                let first = PathBuf::from("/o/a.mp3");
                Ok(if taken(&first) {
                    PathBuf::from("/o/a (converted).mp3")
                } else {
                    first
                })
            })
            .unwrap_or_else(|_| unreachable!());
        assert_eq!(b.path(), Path::new("/o/a (converted).mp3"));
        drop(a);
        assert!(!c.is_claimed(Path::new("/o/a.mp3")));
        assert!(c.reserve(|_| Err("no free name")).is_err());
    }
}
