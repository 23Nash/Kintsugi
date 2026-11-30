#!/usr/bin/env bash
# Usage: check-attribution.sh <base> <head>
# Fails when a commit in base..head is authored or committed by Claude, or
# carries a Co-Authored-By or Claude-Session trailer. The owner is sole author.
set -euo pipefail

commits=$(git rev-list "$1..$2")
bad=0
for sha in $commits; do
  if git show -s --format='%ae%n%ce' "$sha" | grep -qi '@anthropic\.com$'; then
    echo "$sha: author or committer is Claude, not the owner"
    bad=1
  fi
  if git show -s --format=%B "$sha" | grep -qiE '^(Co-Authored-By|Claude-Session):'; then
    echo "$sha: has a Co-Authored-By or Claude-Session trailer"
    bad=1
  fi
done
exit "$bad"
