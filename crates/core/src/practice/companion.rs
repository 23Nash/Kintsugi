//! The Competitive Companion JSON and the URL to problem mapping.

use serde::Deserialize;

use crate::{Error, Result};

/// One problem as the extension sends it. Unknown fields are ignored.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub name: String,
    pub url: String,
    #[serde(default)]
    pub interactive: bool,
    /// Megabytes.
    pub memory_limit: Option<f64>,
    /// Milliseconds.
    pub time_limit: Option<f64>,
    #[serde(default)]
    pub tests: Vec<Sample>,
    pub input: Option<IoKind>,
    pub output: Option<IoKind>,
    pub batch: Option<Batch>,
}

impl Task {
    /// Only a single problem opens in the editor. A batch (a whole contest)
    /// would open one window per problem.
    pub fn opens_editor(&self) -> bool {
        self.batch.as_ref().is_none_or(|batch| batch.size <= 1)
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Batch {
    pub size: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Sample {
    pub input: String,
    pub output: String,
}

/// `{"type": "stdin"}`, `{"type": "file", ...}` or `{"type": "regex", ...}`.
#[derive(Debug, Clone, Deserialize)]
pub struct IoKind {
    #[serde(rename = "type")]
    pub kind: String,
}

/// Which problem a URL names, and where its folder sits under the root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProblemRef {
    pub judge: &'static str,
    pub external_id: String,
    /// Folder name under `<root>/<judge>`: the external id without "/".
    pub dir_name: String,
}

/// Maps a Codeforces problem page URL to `{contest}/{index}`. Any other URL is a
/// validation error that names it.
pub fn map_url(url: &str) -> Result<ProblemRef> {
    let unsupported = || Error::Validation {
        message: format!(
            "Kintsugi can't make a folder for {url}: only Codeforces problem pages are supported"
        ),
        field: None,
    };
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .ok_or_else(unsupported)?;
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    if !matches!(host, "codeforces.com" | "www.codeforces.com") {
        return Err(unsupported());
    }
    let path = path.split(['?', '#']).next().unwrap_or("");
    let parts: Vec<&str> = path.trim_end_matches('/').split('/').collect();
    let (contest, index) = match parts.as_slice() {
        ["contest", c, "problem", i] | ["gym", c, "problem", i] => (*c, *i),
        ["problemset", "problem", c, i] => (*c, *i),
        _ => return Err(unsupported()),
    };
    let plain = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric());
    if !plain(contest) || !contest.chars().all(|c| c.is_ascii_digit()) || !plain(index) {
        return Err(unsupported());
    }
    Ok(ProblemRef {
        judge: "codeforces",
        external_id: format!("{contest}/{index}"),
        dir_name: format!("{contest}{index}"),
    })
}

#[cfg(test)]
mod tests {
    use super::{Task, map_url};

    fn task(extra: &str) -> Task {
        let json = format!(r#"{{"name": "A", "url": "u"{extra}}}"#);
        serde_json::from_str(&json).unwrap()
    }

    #[test]
    fn only_a_single_problem_opens_the_editor() {
        assert!(task("").opens_editor());
        assert!(task(r#", "batch": {"id": "b", "size": 1}"#).opens_editor());
        assert!(!task(r#", "batch": {"id": "b", "size": 7}"#).opens_editor());
    }

    #[test]
    fn maps_the_three_codeforces_shapes() {
        for url in [
            "https://codeforces.com/contest/1950/problem/C",
            "https://codeforces.com/problemset/problem/1950/C",
            "https://codeforces.com/gym/1950/problem/C?locale=en#x",
            "http://www.codeforces.com/contest/1950/problem/C/",
        ] {
            let found = map_url(url).unwrap();
            assert_eq!(found.judge, "codeforces", "{url}");
            assert_eq!(found.external_id, "1950/C", "{url}");
            assert_eq!(found.dir_name, "1950C", "{url}");
        }
    }

    #[test]
    fn other_urls_are_validation_errors_naming_the_url() {
        for url in [
            "https://atcoder.jp/contests/abc300/tasks/abc300_a",
            "https://codeforces.com/contest/1950",
            "https://codeforces.com/contest/19x0/problem/C",
            "https://codeforces.com/contest/1950/problem/..",
            "https://evil.com/codeforces.com/contest/1/problem/A",
            "not a url",
        ] {
            let error = map_url(url).unwrap_err();
            assert!(
                matches!(error, crate::Error::Validation { .. }),
                "{url}: {error}"
            );
            assert!(error.to_string().contains(url), "{url}");
        }
    }
}
