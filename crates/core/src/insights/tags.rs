//! Codeforces tags to topics.

use std::collections::BTreeSet;

/// Raw tag to topic. Tags not listed and not in `DROPPED` are unknown.
const TOPICS: &[(&str, &str)] = &[
    ("graphs", "graphs"),
    ("dfs and similar", "graphs"),
    ("shortest paths", "graphs"),
    ("2-sat", "graphs"),
    ("data structures", "data-structures"),
    ("dsu", "data-structures"),
    ("strings", "strings"),
    ("hashing", "strings"),
    ("string suffix structures", "strings"),
    ("combinatorics", "combinatorics"),
    ("probabilities", "combinatorics"),
    ("number theory", "number-theory"),
    ("chinese remainder theorem", "number-theory"),
    ("binary search", "binary-search"),
    ("ternary search", "binary-search"),
    ("brute force", "brute-force"),
    ("meet-in-the-middle", "brute-force"),
    ("flows", "flows"),
    ("graph matchings", "flows"),
    ("fft", "algebra"),
    ("matrices", "algebra"),
    ("implementation", "implementation"),
    ("expression parsing", "implementation"),
    ("math", "math"),
    ("greedy", "greedy"),
    ("dp", "dp"),
    ("trees", "trees"),
    ("two pointers", "two-pointers"),
    ("sortings", "sortings"),
    ("bitmasks", "bitmasks"),
    ("constructive algorithms", "constructive"),
    ("geometry", "geometry"),
    ("games", "games"),
    ("divide and conquer", "divide-and-conquer"),
    ("interactive", "interactive"),
];

/// Tags that say nothing about the problem's content.
const DROPPED: &[&str] = &["*special", "schedules"];

/// What a raw Codeforces tag means.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tag {
    Topic(&'static str),
    /// Known, but not a topic.
    Dropped,
    /// Not in the table: counted as unmapped.
    Unknown,
}

pub fn classify(raw: &str) -> Tag {
    if let Some((_, topic)) = TOPICS.iter().find(|(tag, _)| *tag == raw) {
        return Tag::Topic(topic);
    }
    if DROPPED.contains(&raw) {
        return Tag::Dropped;
    }
    Tag::Unknown
}

/// The topic for a raw tag, if it has one.
pub fn canonical_topic(raw: &str) -> Option<&'static str> {
    match classify(raw) {
        Tag::Topic(topic) => Some(topic),
        _ => None,
    }
}

/// A catalogue `tags` JSON array, split into topics and unknown tags.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct ParsedTags {
    /// Distinct, sorted.
    pub topics: BTreeSet<&'static str>,
    /// Tags in neither the table nor `DROPPED`, in input order.
    pub unknown: Vec<String>,
}

/// Parse a catalogue `tags` JSON array. Bad JSON gives no tags.
pub fn parse_tags(tags_json: &str) -> ParsedTags {
    let raw: Vec<String> = serde_json::from_str(tags_json).unwrap_or_default();
    let mut parsed = ParsedTags::default();
    for tag in raw {
        match classify(&tag) {
            Tag::Topic(topic) => {
                parsed.topics.insert(topic);
            }
            Tag::Dropped => {}
            Tag::Unknown => parsed.unknown.push(tag),
        }
    }
    parsed
}

/// Sorted, distinct topics for a catalogue `tags` JSON array.
pub fn topics_of_json(tags_json: &str) -> Vec<String> {
    parse_tags(tags_json)
        .topics
        .into_iter()
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn topics_of_json_sorts_dedups_and_drops() {
        assert_eq!(
            topics_of_json(r#"["shortest paths","dp","dfs and similar","*special","nope"]"#),
            ["dp", "graphs"]
        );
        assert!(topics_of_json("not json").is_empty());
    }

    #[test]
    fn parse_tags_splits_topics_and_unknown() {
        let parsed = parse_tags(r#"["dp","nope","*special","dfs and similar","dp","odd"]"#);
        assert_eq!(
            parsed.topics.into_iter().collect::<Vec<_>>(),
            ["dp", "graphs"]
        );
        assert_eq!(parsed.unknown, ["nope", "odd"]);
        assert_eq!(parse_tags("not json"), ParsedTags::default());
    }

    #[test]
    fn related_tags_share_a_topic() {
        assert_eq!(canonical_topic("dfs and similar"), Some("graphs"));
        assert_eq!(canonical_topic("shortest paths"), Some("graphs"));
        assert_eq!(canonical_topic("dsu"), Some("data-structures"));
        assert_eq!(
            canonical_topic("constructive algorithms"),
            Some("constructive")
        );
    }

    #[test]
    fn every_tag_in_the_plan_maps_or_is_dropped() {
        let listed = [
            "graphs",
            "dfs and similar",
            "shortest paths",
            "2-sat",
            "data structures",
            "dsu",
            "strings",
            "hashing",
            "string suffix structures",
            "combinatorics",
            "probabilities",
            "number theory",
            "chinese remainder theorem",
            "binary search",
            "ternary search",
            "brute force",
            "meet-in-the-middle",
            "flows",
            "graph matchings",
            "fft",
            "matrices",
            "implementation",
            "expression parsing",
            "math",
            "greedy",
            "dp",
            "trees",
            "two pointers",
            "sortings",
            "bitmasks",
            "constructive algorithms",
            "geometry",
            "games",
            "divide and conquer",
            "interactive",
        ];
        for raw in listed {
            assert!(matches!(classify(raw), Tag::Topic(_)), "{raw}");
        }
        assert_eq!(classify("*special"), Tag::Dropped);
        assert_eq!(classify("schedules"), Tag::Dropped);
    }

    #[test]
    fn an_unknown_tag_maps_to_nothing() {
        assert_eq!(classify("quantum"), Tag::Unknown);
        assert_eq!(canonical_topic("quantum"), None);
        assert_eq!(canonical_topic("*special"), None);
    }
}
