//! Caches of the landscape model: port of `DirectCache` and of the `ConcurrentHashMap` memo maps.
//!
//! Every cached value is a pure function of its key, so a hit or a miss never changes a result (as in Java). The
//! builders may call back into the model (and into the same cache), so no lock is held while a value is built.

use crate::noise;
use std::collections::HashMap;
use std::hash::Hash;
use std::sync::{Arc, Mutex};

/// `DirectCache`: a direct-mapped two-choice cache of values keyed by a pair of longs.
pub struct DirectCache<T> {
    slots: Box<[Mutex<Option<(i64, i64, Arc<T>)>>]>,
    mask: usize,
}

impl<T> DirectCache<T> {
    /// A cache of `size` slots (a power of two).
    pub fn new(size: usize) -> Self {
        assert!(size.is_power_of_two(), "cache size must be a power of two: {size}");
        DirectCache { slots: (0..size).map(|_| Mutex::new(None)).collect(), mask: size - 1 }
    }

    fn lookup(&self, i: usize, tx: i64, tz: i64) -> Result<Arc<T>, bool> {
        let g = self.slots[i].lock().unwrap();
        match &*g {
            Some((x, z, v)) if *x == tx && *z == tz => Ok(v.clone()),
            Some(_) => Err(true),
            None => Err(false),
        }
    }

    /// The cached value of (tx, tz), or `None` (`DirectCache.peek`).
    pub fn peek(&self, tx: i64, tz: i64) -> Option<Arc<T>> {
        let h = noise::mix(tx.wrapping_mul(0x9E3779B97F4A7C15u64 as i64).wrapping_add(tz));
        if let Ok(v) = self.lookup((h as i32 as usize) & self.mask, tx, tz) {
            return Some(v);
        }
        self.lookup((((h as u64) >> 32) as usize) & self.mask, tx, tz).ok()
    }

    /// The value of (tx, tz), built with `build` on a miss.
    pub fn get(&self, tx: i64, tz: i64, build: impl FnOnce() -> T) -> Arc<T> {
        let h = noise::mix(tx.wrapping_mul(0x9E3779B97F4A7C15u64 as i64).wrapping_add(tz));
        let i1 = (h as i32 as usize) & self.mask;
        let full1 = match self.lookup(i1, tx, tz) {
            Ok(v) => return v,
            Err(full) => full,
        };
        let i2 = (((h as u64) >> 32) as usize) & self.mask;
        let full2 = match self.lookup(i2, tx, tz) {
            Ok(v) => return v,
            Err(full) => full,
        };
        let value = Arc::new(build());
        let slot = if !full1 {
            i1
        } else if !full2 {
            i2
        } else if (h & 0x8000_0000) == 0 {
            i1
        } else {
            i2
        };
        *self.slots[slot].lock().unwrap() = Some((tx, tz, value.clone()));
        value
    }
}

/// A memo map with Java's `get`/`put`/`size`/`clear` (the size limits of the Java maps are kept: they only bound memory).
pub struct ConcMap<K, V> {
    map: Mutex<HashMap<K, V>>,
}

impl<K: Eq + Hash, V: Clone> ConcMap<K, V> {
    pub fn new() -> Self {
        ConcMap { map: Mutex::new(HashMap::new()) }
    }

    pub fn get(&self, k: &K) -> Option<V> {
        self.map.lock().unwrap().get(k).cloned()
    }

    /// Puts the value, first clearing the map when it holds more than `limit` entries (the Java pattern
    /// `if (map.size() > limit) map.clear(); map.put(k, v)`).
    pub fn put_limited(&self, k: K, v: V, limit: usize) {
        let mut m = self.map.lock().unwrap();
        if m.len() > limit {
            m.clear();
        }
        m.insert(k, v);
    }
}

impl<K: Eq + Hash, V: Clone> Default for ConcMap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}
