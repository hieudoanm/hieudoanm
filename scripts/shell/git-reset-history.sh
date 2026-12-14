#!/usr/bin/env bash
# Squash a repo's entire history into a single root commit
# ("feat: initial commit") and optionally force-push it.
#
# Usage:
#   ./git-reset-history.sh [repo-dir]            # rewrite local history only
#   ./git-reset-history.sh [repo-dir] --push     # also force-push to origin
#
# Notes:
#   - Run from anywhere; repo-dir defaults to the current directory.
#   - The current branch is replaced; a backup ref `refs/backup/pre-reset`
#     keeps the old history reachable until you delete it.
#   - Remote tags are NOT touched — delete them on GitHub if needed.
#   - --push uses --force-with-lease; if it fails because the remote moved,
#     fetch and retry or use git push --force deliberately.
set -euo pipefail

REPO="${1:-.}"
PUSH=0
for arg in "$@"; do
  [[ "$arg" == "--push" ]] && PUSH=1
done

cd "$REPO"

if ! git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  echo "error: $REPO is not a git repository" >&2
  exit 1
fi

BRANCH="$(git branch --show-current)"
if [[ -z "$BRANCH" ]]; then
  echo "error: detached HEAD — check out a branch first" >&2
  exit 1
fi

COUNT="$(git rev-list --count HEAD)"
echo "==> $REPO ($BRANCH): $COUNT commit(s) -> 1"

# Safety backup of the old tip
git update-ref refs/backup/pre-reset HEAD
echo "    backup ref: refs/backup/pre-reset ($(git rev-parse --short HEAD))"

# Build a fresh root commit containing the current working tree
git checkout --orphan reset-tmp
git add -A
git commit --no-verify -m "feat: initial commit"

# Move the real branch here and drop the temp branch
git branch -M "$BRANCH"
git branch -D reset-tmp 2>/dev/null || true

echo "==> done: $(git log --oneline | wc -l | tr -d ' ') commit(s) on $BRANCH"

if [[ "$PUSH" -eq 1 ]]; then
  echo "==> force-pushing $BRANCH to origin"
  git push --force-with-lease origin "$BRANCH"
  echo "==> pushed. Old commits remain reachable via refs/backup/pre-reset locally"
  echo "    and via GitHub's cached views until GC — delete the backup with:"
  echo "    git update-ref -d refs/backup/pre-reset"
else
  echo "==> local only. To publish: git push --force-with-lease origin $BRANCH"
fi
