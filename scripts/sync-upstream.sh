#!/usr/bin/env bash
# Merge the latest upstream moviebox-tui into a fresh branch for review.
set -euo pipefail
git remote get-url upstream >/dev/null 2>&1 || git remote add upstream https://github.com/mesamirh/MovieBox-Tui.git
git fetch upstream
BR="sync-upstream-$(date +%Y%m%d)"
git switch -c "$BR"
git merge upstream/main || { echo "Resolve conflicts, then: cargo build && git commit"; exit 1; }
echo "Merged on branch $BR. Run cargo build/test, then open a PR."
