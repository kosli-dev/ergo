use std::panic::{AssertUnwindSafe, catch_unwind};
use std::thread;

pub(crate) fn workers() -> usize {
    thread::available_parallelism().map_or(1, |count| count.get())
}

pub(crate) fn map_in_order<T: Sync, R: Send>(
    items: &[T],
    workers: usize,
    f: impl Fn(&T) -> R + Sync,
) -> Result<Vec<R>, usize> {
    if items.is_empty() {
        return Ok(Vec::new());
    }
    let size = items.len().div_ceil(workers.max(1));
    let f = &f;
    thread::scope(|scope| {
        let handles: Vec<_> = items
            .chunks(size)
            .enumerate()
            .map(|(chunk, part)| {
                let start = chunk * size;
                (start, scope.spawn(move || map_chunk(part, start, f)))
            })
            .collect();
        let mut results = Vec::with_capacity(items.len());
        for (start, handle) in handles {
            results.extend(handle.join().unwrap_or(Err(start))?);
        }
        Ok(results)
    })
}

fn map_chunk<T, R>(part: &[T], start: usize, f: &impl Fn(&T) -> R) -> Result<Vec<R>, usize> {
    part.iter()
        .enumerate()
        .map(|(offset, item)| {
            catch_unwind(AssertUnwindSafe(|| f(item))).map_err(|_| start + offset)
        })
        .collect()
}

#[cfg(test)]
mod tests;
