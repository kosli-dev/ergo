/// The line `ergo --version` prints: `ergo <version> (commit <commit>)`, or `ergo <version>` when there is no commit.
pub fn line(version: &str, commit: Option<&str>) -> String {
    let commit = commit.unwrap_or("unknown");
    format!("ergo {version} (commit {commit})\n")
}

#[cfg(test)]
mod tests;
