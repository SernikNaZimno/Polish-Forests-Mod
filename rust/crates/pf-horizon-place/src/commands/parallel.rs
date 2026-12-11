//! The parallel probes of the searches (Java: parallel streams in `PolishForestsCommands.SEARCH_POOL`, which leaves two
//! processors to the server and the world generation). Scoped threads of the standard library; the results do not
//! depend on the thread count (the model and the classifier are thread-safe and pure).

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// Indices handed to a thread at a time by [`first`].
const CHUNK: usize = 64;

/// Threads of a search: the processors less two, at least one.
pub fn threads() -> usize {
    std::thread::available_parallelism().map_or(1, |n| n.get()).saturating_sub(2).max(1)
}

/// The least index in `0..n` that passes `test`, or `None` (Java `IntStream.range(0, n).parallel().filter(..)
/// .findFirst()`): threads take chunks of indices in order and stop once a lower index has passed.
pub fn first(n: usize, test: &(dyn Fn(usize) -> bool + Sync)) -> Option<usize> {
    let t = threads().min(n.div_ceil(CHUNK));
    if t <= 1 {
        return (0..n).find(|&i| test(i));
    }
    let next = AtomicUsize::new(0);
    let best = AtomicUsize::new(usize::MAX);
    std::thread::scope(|scope| {
        for _ in 0..t {
            scope.spawn(|| {
                loop {
                    let start = next.fetch_add(1, Ordering::Relaxed) * CHUNK;
                    if start >= n || start > best.load(Ordering::Relaxed) {
                        break;
                    }
                    for i in start..(start + CHUNK).min(n) {
                        if i > best.load(Ordering::Relaxed) {
                            break;
                        }
                        if test(i) {
                            best.fetch_min(i, Ordering::Relaxed);
                            break;
                        }
                    }
                }
            });
        }
    });
    let b = best.into_inner();
    (b != usize::MAX).then_some(b)
}

/// `f(i)` for every index in `0..n`, in index order (Java `IntStream.range(0, n).parallel().forEach(i -> out[i] = ..)`).
pub fn map<T: Send>(n: usize, f: &(dyn Fn(usize) -> T + Sync)) -> Vec<T> {
    let t = threads().min(n);
    if t <= 1 {
        return (0..n).map(f).collect();
    }
    let next = AtomicUsize::new(0);
    let out: Mutex<Vec<Option<T>>> = Mutex::new((0..n).map(|_| None).collect());
    std::thread::scope(|scope| {
        for _ in 0..t {
            scope.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= n {
                        break;
                    }
                    let v = f(i);
                    out.lock().unwrap_or_else(|p| p.into_inner())[i] = Some(v);
                }
            });
        }
    });
    out.into_inner().unwrap_or_else(|p| p.into_inner()).into_iter().map(|v| v.expect("every index mapped")).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn first_is_the_least_passing_index() {
        for n in [0, 1, 63, 64, 65, 1000, 4096] {
            for hit in [0, 5, 64, 500, 999, 4000] {
                let expected = (hit < n).then_some(hit);
                assert_eq!(super::first(n, &|i| i >= hit), expected, "n {n} hit {hit}");
            }
        }
    }

    #[test]
    fn map_keeps_the_order() {
        let v = super::map(1000, &|i| i * 2);
        assert!(v.iter().enumerate().all(|(i, &x)| x == i * 2));
    }
}
