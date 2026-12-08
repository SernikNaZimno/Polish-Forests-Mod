//! Memo tables shared by the generation threads: port of `pl.polishforests.worldgen.memo` (`MemoLongTable`,
//! `MemoTable`).
//!
//! The memoized values are pure functions of their keys, so a hit or a miss never changes a result; the tables only
//! save work. [`MemoLongTable`] keeps Java's layout (sets of [`WAYS`] slots of one `u64` each, bit 0 the valid bit);
//! [`MemoTable`] keeps the set-associative shape with a small lock per set instead of Java's opaque object slots.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

/// Slots of a set.
pub const WAYS: usize = 4;

/// A memo table of `u64` entries without locks, in sets of [`WAYS`] adjacent slots: a key's hash picks a set, a new
/// entry goes to the first slot and the others move one slot on (the last one drops out).
pub struct MemoLongTable {
    slots: Box<[AtomicU64]>,
    shift: u32,
}

impl MemoLongTable {
    /// A table of 2^`bits` slots (2 ≤ `bits` ≤ 30).
    pub fn new(bits: u32) -> Self {
        assert!((2..=30).contains(&bits), "bits {bits}");
        let slots = (0..1usize << bits).map(|_| AtomicU64::new(0)).collect();
        MemoLongTable { slots, shift: 64 - bits }
    }

    fn set(&self, hash: i64) -> usize {
        (((hash as u64) >> self.shift) as usize) & !(WAYS - 1)
    }

    /// The valid entry of the set of `hash` whose bits under `mask` equal `key`, or 0 when no slot holds one. The mask
    /// must not cover bit 0.
    pub fn find(&self, hash: i64, key: i64, mask: i64) -> i64 {
        let s = self.set(hash);
        for w in 0..WAYS {
            let e = self.slots[s + w].load(Ordering::Relaxed) as i64;
            if e & 1 != 0 && e & mask == key {
                return e;
            }
        }
        0
    }

    /// Puts a valid entry (bit 0 set) into the first slot of the set of `hash`; the entries before the first empty slot
    /// (or before the old copy of the same entry) move one slot on.
    pub fn put(&self, hash: i64, entry: i64) {
        let s = self.set(hash);
        let fresh = entry | 1;
        let mut moved = fresh;
        for w in 0..WAYS {
            let e = self.slots[s + w].swap(moved as u64, Ordering::Relaxed) as i64;
            if e & 1 == 0 || e == fresh {
                return;
            }
            moved = e;
        }
    }

    /// Number of slots.
    pub fn size(&self) -> usize {
        self.slots.len()
    }
}

/// A memo table of immutable entries in sets of [`WAYS`] slots (the object form of [`MemoLongTable`]); the caller finds
/// an entry by its own key test.
pub struct MemoTable<T: Clone> {
    sets: Box<[Mutex<[Option<T>; WAYS]>]>,
    shift: u32,
}

impl<T: Clone> MemoTable<T> {
    /// A table of 2^`bits` slots (2 ≤ `bits` ≤ 30).
    pub fn new(bits: u32) -> Self {
        assert!((2..=30).contains(&bits), "bits {bits}");
        let sets = (0..(1usize << bits) / WAYS).map(|_| Mutex::new([const { None }; WAYS])).collect();
        MemoTable { sets, shift: 64 - bits }
    }

    fn set(&self, hash: i64) -> &Mutex<[Option<T>; WAYS]> {
        &self.sets[((hash as u64) >> self.shift) as usize / WAYS]
    }

    /// The first entry of the set of `hash` that `matches`, cloned.
    pub fn find(&self, hash: i64, matches: impl Fn(&T) -> bool) -> Option<T> {
        let set = self.set(hash).lock().unwrap_or_else(|e| e.into_inner());
        set.iter().flatten().find(|e| matches(e)).cloned()
    }

    /// Puts an entry into the first slot of the set of `hash`; the entries before the first empty slot move one slot on,
    /// the last one drops out when the set is full.
    pub fn put(&self, hash: i64, entry: T) {
        let mut set = self.set(hash).lock().unwrap_or_else(|e| e.into_inner());
        let mut moved = Some(entry);
        for slot in set.iter_mut() {
            let old = std::mem::replace(slot, moved);
            if old.is_none() {
                return;
            }
            moved = old;
        }
    }

    /// Empties every slot.
    pub fn clear(&self) {
        for s in self.sets.iter() {
            *s.lock().unwrap_or_else(|e| e.into_inner()) = [const { None }; WAYS];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_table_finds_what_it_keeps() {
        let t = MemoLongTable::new(4);
        t.put(0, 0x100);
        t.put(0, 0x200);
        assert_eq!(t.find(0, 0x100, !0xF), 0x101);
        assert_eq!(t.find(0, 0x200, !0xF), 0x201);
        assert_eq!(t.find(0, 0x300, !0xF), 0);
    }

    #[test]
    fn object_table_drops_the_oldest_of_a_full_set() {
        let t = MemoTable::new(2);
        for i in 0..5 {
            t.put(0, i);
        }
        assert_eq!(t.find(0, |&e| e == 0), None);
        assert_eq!(t.find(0, |&e| e == 4), Some(4));
    }
}
