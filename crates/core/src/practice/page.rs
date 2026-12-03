//! The URL of a problem's page on its judge. Built here from the judge's
//! stored base URL, so no caller can open an arbitrary address.

use crate::{Error, Pool, Result};

/// Page URL for a problem. Codeforces ids look like `1950/C`.
pub async fn problem_page_url(pool: &Pool, judge: &str, external_id: &str) -> Result<String> {
    let base: Option<Option<String>> =
        sqlx::query_scalar("SELECT base_url FROM judges WHERE slug = ?")
            .bind(judge)
            .fetch_optional(pool)
            .await?;
    let base = base.flatten().ok_or(Error::NotFound)?;
    page_url(judge, &base, external_id)
}

fn page_url(judge: &str, base_url: &str, external_id: &str) -> Result<String> {
    let invalid = || Error::Validation {
        message: format!("{external_id} is not a {judge} problem id"),
        field: Some("externalId".into()),
    };
    if judge == "hackerrank" {
        let slug = !external_id.is_empty()
            && external_id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
        if !slug {
            return Err(invalid());
        }
        return Ok(format!(
            "{}/challenges/{external_id}/problem",
            base_url.trim_end_matches('/')
        ));
    }
    if judge != "codeforces" {
        return Err(invalid());
    }
    let (contest, index) = external_id.split_once('/').ok_or_else(invalid)?;
    let digits = !contest.is_empty() && contest.bytes().all(|b| b.is_ascii_digit());
    let letters = !index.is_empty() && index.bytes().all(|b| b.is_ascii_alphanumeric());
    if !digits || !letters {
        return Err(invalid());
    }
    Ok(format!(
        "{}/problemset/problem/{contest}/{index}",
        base_url.trim_end_matches('/')
    ))
}

#[cfg(test)]
mod tests {
    use super::page_url;

    #[test]
    fn builds_the_codeforces_problem_page() {
        let url = page_url("codeforces", "https://codeforces.com/", "1950/C").unwrap();
        assert_eq!(url, "https://codeforces.com/problemset/problem/1950/C");
        let url = page_url("codeforces", "https://codeforces.com", "1/A1").unwrap();
        assert_eq!(url, "https://codeforces.com/problemset/problem/1/A1");
    }

    #[test]
    fn builds_the_hackerrank_problem_page() {
        let url = page_url(
            "hackerrank",
            "https://www.hackerrank.com/",
            "solve-me-first",
        )
        .unwrap();
        assert_eq!(
            url,
            "https://www.hackerrank.com/challenges/solve-me-first/problem"
        );
        for id in ["", "a/b", "a?x=1", "a#b", "..", "a b"] {
            assert!(
                page_url("hackerrank", "https://www.hackerrank.com", id).is_err(),
                "{id}"
            );
        }
    }

    #[test]
    fn rejects_ids_that_could_change_the_address() {
        for id in [
            "",
            "1950",
            "/C",
            "1950/",
            "x/C",
            "1950/C/../..",
            "1950/C?x=1",
            "1/C#a",
        ] {
            assert!(
                page_url("codeforces", "https://codeforces.com", id).is_err(),
                "{id}"
            );
        }
        assert!(page_url("atcoder", "https://atcoder.jp", "1/A").is_err());
    }
}
