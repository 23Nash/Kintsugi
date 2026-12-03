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
    /// The Java file the folder starts with; its class name is the file stem.
    pub source_file: &'static str,
}

/// Maps a Codeforces or HackerRank problem page URL to a problem. Codeforces
/// ids are `{contest}/{index}`, HackerRank ids are the challenge slug. Any
/// other URL is a validation error that names it.
pub fn map_url(url: &str) -> Result<ProblemRef> {
    let unsupported = || Error::Validation {
        message: format!(
            "Kintsugi can't make a folder for {url}: only Codeforces and HackerRank problem pages are supported"
        ),
        field: None,
    };
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .ok_or_else(unsupported)?;
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    let path = path.split(['?', '#']).next().unwrap_or("");
    let parts: Vec<&str> = path.trim_end_matches('/').split('/').collect();
    match host {
        "codeforces.com" | "www.codeforces.com" => {}
        "hackerrank.com" | "www.hackerrank.com" => {
            return map_hackerrank(&parts).ok_or_else(unsupported);
        }
        _ => return Err(unsupported()),
    }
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
        source_file: "Main.java",
    })
}

/// `/challenges/{slug}/problem` and `/contests/{x}/challenges/{slug}[/problem]`.
fn map_hackerrank(parts: &[&str]) -> Option<ProblemRef> {
    let slug = match parts {
        ["challenges", slug, "problem"] => *slug,
        ["contests", x, "challenges", slug] | ["contests", x, "challenges", slug, "problem"]
            if plain_slug(x) =>
        {
            *slug
        }
        _ => return None,
    };
    plain_slug(slug).then(|| ProblemRef {
        judge: "hackerrank",
        external_id: slug.to_owned(),
        dir_name: slug.to_owned(),
        source_file: "Solution.java",
    })
}

fn plain_slug(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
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
    fn maps_the_hackerrank_shapes_to_the_slug() {
        for url in [
            "https://www.hackerrank.com/challenges/solve-me-first/problem",
            "https://www.hackerrank.com/challenges/solve-me-first/problem?isFullScreen=true",
            "https://www.hackerrank.com/contests/week-1/challenges/solve-me-first",
            "https://www.hackerrank.com/contests/week-1/challenges/solve-me-first/problem",
            "http://hackerrank.com/challenges/solve-me-first/problem/",
        ] {
            let found = map_url(url).unwrap();
            assert_eq!(found.judge, "hackerrank", "{url}");
            assert_eq!(found.external_id, "solve-me-first", "{url}");
            assert_eq!(found.dir_name, "solve-me-first", "{url}");
            assert_eq!(found.source_file, "Solution.java", "{url}");
        }
        assert_eq!(
            map_url("https://codeforces.com/contest/1/problem/A")
                .unwrap()
                .source_file,
            "Main.java"
        );
    }

    #[test]
    fn other_hackerrank_urls_are_rejected() {
        for url in [
            "https://www.hackerrank.com/challenges",
            "https://www.hackerrank.com/challenges/../problem",
            "https://www.hackerrank.com/challenges/a.b/problem",
            "https://www.hackerrank.com/domains/algorithms",
            "https://www.hackerrank.com/contests/week-1/challenges",
            "https://evil.com/www.hackerrank.com/challenges/x/problem",
        ] {
            assert!(map_url(url).is_err(), "{url}");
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
