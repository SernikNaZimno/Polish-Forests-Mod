//! `ColumnCache`: a lossy cache of the column summaries outside a chunk (and of the samples, for the chunk that needs
//! them next), two slots per key. A summary is a pure function of the column, so hits and losses never change a plan;
//! only [`ColumnCache::take_sample`] (the reuse of a sample) depends on what the cache still holds.

use crate::landscape::ColumnSample;
use crate::noise;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

pub static MISSES: AtomicU64 = AtomicU64::new(0);
pub static HITS: AtomicU64 = AtomicU64::new(0);
pub static REUSED: AtomicU64 = AtomicU64::new(0);

#[derive(Clone)]
struct Entry {
    key: i64,
    summary: i32,
    sample: Option<Box<ColumnSample>>,
}

pub struct ColumnCache {
    slots: Mutex<Vec<Option<Entry>>>,
    mask: usize,
}

impl ColumnCache {
    /// A cache of `size` slots (a power of two).
    pub fn new(size: usize) -> Self {
        assert!(size > 0 && size.is_power_of_two(), "cache size must be a power of two: {size}");
        ColumnCache { slots: Mutex::new(Vec::new()), mask: size - 1 }
    }

    pub fn key(x: i32, z: i32) -> i64 {
        ((x as i64) << 32) | (z as i64 & 0xFFFF_FFFF)
    }

    fn slots_of(&self, key: i64) -> (usize, usize, i64) {
        let h = noise::mix(key.wrapping_mul(0x9E37_79B9_7F4A_7C15_u64 as i64));
        ((h as i32 as usize) & self.mask, (((h as u64) >> 32) as i32 as usize) & self.mask, h)
    }

    fn find<'v>(&self, slots: &'v [Option<Entry>], key: i64) -> Option<&'v Entry> {
        let (i1, i2, _) = self.slots_of(key);
        match &slots[i1] {
            Some(e) if e.key == key => Some(e),
            _ => match &slots[i2] {
                Some(e) if e.key == key => Some(e),
                _ => None,
            },
        }
    }

    fn put(&self, slots: &mut [Option<Entry>], e: Entry) {
        let (i1, i2, h) = self.slots_of(e.key);
        let free = |s: &Option<Entry>| s.as_ref().is_none_or(|x| x.key == e.key);
        let slot = if free(&slots[i1]) {
            i1
        } else if free(&slots[i2]) {
            i2
        } else if h & 0x8000_0000 == 0 {
            i1
        } else {
            i2
        };
        slots[slot] = Some(e);
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Vec<Option<Entry>>> {
        let mut g = self.slots.lock().unwrap_or_else(|p| p.into_inner());
        if g.is_empty() {
            g.resize(self.mask + 1, None);
        }
        g
    }

    /// The summary of column (x, z), sampled and computed by `summary` on a miss.
    pub fn summary(&self, x: i32, z: i32, sampler: &dyn Fn(i32, i32) -> ColumnSample, summary: impl Fn(&ColumnSample) -> i32) -> i32 {
        let key = Self::key(x, z);
        if let Some(e) = self.find(&self.lock(), key) {
            HITS.fetch_add(1, Ordering::Relaxed);
            return e.summary;
        }
        MISSES.fetch_add(1, Ordering::Relaxed);
        let s = sampler(x, z);
        let v = summary(&s);
        let mut g = self.lock();
        self.put(&mut g, Entry { key, summary: v, sample: Some(Box::new(s)) });
        v
    }

    /// Publishes the summary of a column of a built chunk.
    pub fn publish(&self, x: i32, z: i32, summary: i32) {
        let key = Self::key(x, z);
        let mut g = self.lock();
        if self.find(&g, key).is_none() {
            self.put(&mut g, Entry { key, summary, sample: None });
        }
    }

    /// Takes the cached sample of a column, or `None`.
    pub fn take_sample(&self, x: i32, z: i32) -> Option<ColumnSample> {
        let key = Self::key(x, z);
        let mut g = self.lock();
        let e = self.find(&g, key)?.clone();
        let sample = e.sample?;
        self.put(&mut g, Entry { key, summary: e.summary, sample: None });
        REUSED.fetch_add(1, Ordering::Relaxed);
        Some(*sample)
    }
}
