//! Reading many small files is mostly waiting, for the disk and for the antivirus, so several are read at the same time.

use std::convert::Infallible;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

/// Each one may hold a whole file and its pictures, and a pack of a stranger may bring the largest that are allowed.
const MOST: usize = 4;

/// The work done on every item, in the order of the items.
pub fn together<T: Sync, R: Send>(items: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let Ok(done) = try_together(items, |item| Ok::<_, Infallible>(work(item)));
    done
}

/// The same for a work that may fail. After an error nothing else begins, and the one of the first item is told.
pub(crate) fn try_together<T: Sync, R: Send, E: Send>(
    items: &[T],
    work: impl Fn(&T) -> Result<R, E> + Sync,
) -> Result<Vec<R>, E> {
    // The web has no threads and says so here.
    let hands = std::thread::available_parallelism()
        .map_or(1, usize::from)
        .min(MOST)
        .min(items.len());
    if hands < 2 {
        return items.iter().map(work).collect();
    }
    let (next, failed) = (AtomicUsize::new(0), AtomicBool::new(false));
    let take = || {
        let mut done = Vec::new();
        // What is taken is always finished, so no item before the one that fails is left without an answer.
        while !failed.load(Ordering::Relaxed) {
            let at = next.fetch_add(1, Ordering::Relaxed);
            let Some(item) = items.get(at) else { break };
            let result = work(item);
            if result.is_err() {
                failed.store(true, Ordering::Relaxed);
            }
            done.push((at, result));
        }
        done
    };
    let mut done = std::thread::scope(|scope| {
        // Without room for more threads, this one does the work of the rest.
        let others: Vec<_> = (1..hands)
            .map_while(|_| std::thread::Builder::new().spawn_scoped(scope, take).ok())
            .collect();
        let mut done = take();
        for other in others {
            match other.join() {
                Ok(more) => done.extend(more),
                Err(panic) => std::panic::resume_unwind(panic),
            }
        }
        done
    });
    done.sort_unstable_by_key(|(at, _)| *at);
    done.into_iter().map(|(_, result)| result).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_is_done_once_and_in_order() {
        for count in [0, 1, 2, 100] {
            let items: Vec<usize> = (0..count).collect();
            let doubled: Vec<usize> = items.iter().map(|n| n * 2).collect();
            assert_eq!(together(&items, |n| n * 2), doubled);
        }
    }

    #[test]
    fn the_first_error_stops_the_rest() {
        let items: Vec<usize> = (0..10_000).collect();
        let begun = AtomicUsize::new(0);
        let result = try_together(&items, |n| {
            begun.fetch_add(1, Ordering::Relaxed);
            std::thread::sleep(std::time::Duration::from_micros(50));
            if *n >= 20 { Err(*n) } else { Ok(*n) }
        });
        assert_eq!(result, Err(20));
        assert!(begun.into_inner() < 100);
    }

    #[test]
    fn there_are_never_more_than_four_at_once() {
        let (now, most) = (AtomicUsize::new(0), AtomicUsize::new(0));
        together(&[(); 64], |()| {
            most.fetch_max(now.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
            std::thread::sleep(std::time::Duration::from_micros(200));
            now.fetch_sub(1, Ordering::SeqCst);
        });
        assert!(most.into_inner() <= MOST);
    }
}
