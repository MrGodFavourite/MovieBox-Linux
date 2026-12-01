#!/usr/bin/env bash
# Bring a new upstream moviebox-tui release into this fork.
#   ./scripts/sync-upstream.sh v0.1.31
#
# How it works: the branch "upstream" holds clean copies of upstream releases
# only. We add the new release there, then merge that branch into a new
# "sync-<tag>" branch. Git uses the previous upstream copy as the common
# ancestor, so only real conflicts need your attention.
set -euo pipefail

TAG="${1:?usage: $0 <upstream-tag>   e.g. $0 v0.1.31}"
UPSTREAM_URL="${UPSTREAM_URL:-https://github.com/mesamirh/MovieBox-Tui.git}"

[ -z "$(git status --porcelain)" ] || { echo "Commit or stash your changes first."; exit 1; }

if ! git show-ref --verify --quiet refs/heads/upstream; then
    LAST="$(git tag -l 'upstream-v*' --sort=-v:refname | head -n1)"
    [ -n "$LAST" ] || { echo "No upstream-v* tag found. Did you push tags? (git fetch --tags)"; exit 1; }
    git branch upstream "$LAST"
fi

git remote get-url upstream-src >/dev/null 2>&1 || git remote add upstream-src "$UPSTREAM_URL"
git fetch --no-tags upstream-src "refs/tags/$TAG:refs/tags/upstream-$TAG"

START="$(git rev-parse --abbrev-ref HEAD)"
git switch -q upstream
git rm -rq --ignore-unmatch .
git clean -fdq
git archive "refs/tags/upstream-$TAG" | tar -x
git add -A
if git diff --cached --quiet; then echo "Nothing new in $TAG."; git switch -q "$START"; exit 0; fi
git commit -qm "Import upstream $TAG"

git switch -q "$START"
git switch -qc "sync-$TAG"
if git merge upstream -m "Merge upstream $TAG"; then
    echo "$TAG" > UPSTREAM_VERSION
    git add UPSTREAM_VERSION && git commit -qm "Record upstream version $TAG"
    echo; echo "Merged cleanly on branch sync-$TAG. Next: cargo fmt, test, build, push, open a PR."
else
    echo; echo "CONFLICTS. See docs/UPSTREAM-UPDATE.md, section 'If there are conflicts'."
    echo "When all are fixed:  echo $TAG > UPSTREAM_VERSION && git add -A && git commit"
    exit 1
fi
