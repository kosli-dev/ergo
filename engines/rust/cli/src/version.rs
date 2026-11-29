/// The line `ergo --version` prints: `ergo <version> (commit <commit>)`, or `ergo <version>` when there is no commit.
pub fn line(version: &str, commit: Option<&str>) -> String {
    match commit {
        Some(commit) => format!("ergo {version} (commit {commit})\n"),
        None => format!("ergo {version}\n"),
    }
}

#[cfg(test)]
mod tests;
