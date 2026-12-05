pub(crate) fn workers() -> usize {
    1
}

pub(crate) fn map_in_order<T: Sync, R: Send>(
    items: &[T],
    workers: usize,
    f: impl Fn(&T) -> R + Sync,
) -> Result<Vec<R>, usize> {
    let _ = (items, workers, f);
    Ok(Vec::new())
}

#[cfg(test)]
mod tests;
