use ergo_policy_engine::examples::Example;
use ergo_policy_engine::vary::{ChangeFindings, Plan};
use serde_json::Value;
use std::io;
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
    map_in_order_with(items, workers, |_| Ok(()), f)
}

pub(crate) fn findings_in_order(
    plan: &Plan,
    workers: usize,
    build: impl Fn(&Example) -> Value + Sync,
) -> Result<Vec<Option<ChangeFindings>>, usize> {
    let changes: Vec<usize> = (0..plan.len()).collect();
    map_in_order(&changes, workers, |at| plan.findings_by(*at, &build))
}

fn map_in_order_with<T: Sync, R: Send>(
    items: &[T],
    workers: usize,
    allow_start: impl Fn(usize) -> io::Result<()>,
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
                let handle = allow_start(chunk).and_then(|()| {
                    thread::Builder::new().spawn_scoped(scope, move || map_chunk(part, start, f))
                });
                (start, handle)
            })
            .collect();
        let mut results = Vec::with_capacity(items.len());
        for (start, handle) in handles {
            let handle = handle.map_err(|_| start)?;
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
