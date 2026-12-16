#!/usr/bin/env bash

set -Eeuo pipefail

# ============================================================
# Git Repository Cleanup
#
# Usage:
#   ./shell/git-cleanup.sh
#   ./shell/git-cleanup.sh ~/Projects/github
#   ./shell/git-cleanup.sh ~/Projects/github --days 90
#   ./shell/git-cleanup.sh ~/Projects/github --apply
#   ./shell/git-cleanup.sh ~/Projects/github --days 90 --apply
# ============================================================

ROOT_DIR="$PWD"
STALE_DAYS=180
APPLY=false

START_TIME=$(date +%s)

TOTAL=0
STALE=0
DIRTY=0
NO_REMOTE=0
MERGED_BRANCHES=0
DELETED_BRANCHES=0
ORPHAN_COMMITS=0
PRUNED_COMMITS=0
FAILED=0

RESET='\033[0m'
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[0;33m'
BLUE='\033[0;34m'
GRAY='\033[0;90m'

[[ -t 1 ]] || {
    RESET=''
    RED=''
    GREEN=''
    YELLOW=''
    BLUE=''
    GRAY=''
}

timestamp() { date '+%Y-%m-%d %H:%M:%S'; }

log() {
    local level="$1" color="$2" message="$3"
    printf '%b[%s] %b%-7s%b %s\n' \
        "$GRAY" "$(date +%T)" "$color" "$level" "$RESET" "$message"
}

info() { log INFO "$BLUE" "$1"; }
success() { log SUCCESS "$GREEN" "$1"; }
warn() { log WARN "$YELLOW" "$1"; }
error() { log ERROR "$RED" "$1"; }

elapsed() {
    local seconds=$(( $(date +%s) - START_TIME ))
    printf '%02d:%02d:%02d' \
        $((seconds / 3600)) \
        $(((seconds % 3600) / 60)) \
        $((seconds % 60))
}

parse_arguments() {
    while [[ $# -gt 0 ]]; do
        case "$1" in
            --days)
                [[ $# -ge 2 ]] || {
                    error "--days requires a number."
                    exit 1
                }
                STALE_DAYS="$2"
                shift 2
                ;;
            --apply)
                APPLY=true
                shift
                ;;
            --help|-h)
                echo "Usage: ./shell/git-cleanup.sh [directory] [--days N] [--apply]"
                exit 0
                ;;
            -*)
                error "Unknown option: $1"
                exit 1
                ;;
            *)
                ROOT_DIR="$1"
                shift
                ;;
        esac
    done

    [[ "$STALE_DAYS" =~ ^[0-9]+$ ]] || {
        error "Days must be a non-negative integer."
        exit 1
    }
}

find_repositories() {
    local result=()

    while IFS= read -r -d '' git_dir; do
        result+=("${git_dir%/.git}")
    done < <(
        find "$ROOT_DIR" -mindepth 1 -maxdepth 3 \
            -type d -name .git -prune -print0
    )

    REPOSITORIES=("${result[@]}")
    TOTAL=${#REPOSITORIES[@]}
}

inspect_repository() {
    local repo="$1"
    local index="$2"
    local total="$3"
    local name="${repo##*/}"

    echo
    printf '%b▸ %s %b(%d/%d)%b\n' \
        "$BLUE" "$name" "$GRAY" "$index" "$total" "$RESET"

    cd "$repo"

    # Sync remote-tracking refs and drop stale ones (local-only change).
    if ! git fetch --all --prune --quiet 2>/dev/null; then
        warn "git fetch --all --prune failed (offline or auth); continuing with local refs."
    fi

    # Last commit date
    local last_commit
    local last_timestamp
    local age_days

    last_timestamp=$(git log -1 --format=%ct 2>/dev/null || true)

    if [[ -z "$last_timestamp" ]]; then
        warn "Repository has no commits."
        age_days=-1
    else
        age_days=$(( ($(date +%s) - last_timestamp) / 86400 ))
        last_commit=$(git log -1 --format='%h %s' 2>/dev/null || true)

        info "Last commit (${age_days}d ago): $last_commit"

        if (( age_days >= STALE_DAYS )); then
            warn "Repository is stale."
            STALE=$((STALE + 1))
        fi
    fi

    # Working tree
    if [[ -n "$(git status --porcelain)" ]]; then
        warn "Uncommitted changes detected."
        DIRTY=$((DIRTY + 1))
    else
        success "Working tree clean."
    fi

    # Remote
    if [[ -z "$(git remote)" ]]; then
        warn "No remote configured."
        NO_REMOTE=$((NO_REMOTE + 1))
    else
        while IFS= read -r remote; do
            info "Remote $remote: $(git remote get-url "$remote" 2>/dev/null || true)"
        done < <(git remote)
    fi

    # Orphan (unreachable) commits — kept alive only by the reflog
    local orphan_count
    orphan_count=$(git fsck --unreachable --no-progress 2>/dev/null \
        | grep -c '^unreachable commit' || true)

    if [[ "$orphan_count" -gt 0 ]]; then
        ORPHAN_COMMITS=$((ORPHAN_COMMITS + orphan_count))
        warn "Orphan commits detected: $orphan_count"

        if [[ "$APPLY" == true ]]; then
            if git reflog expire --expire=now --all \
                && git gc --prune=now --quiet; then
                success "Pruned $orphan_count orphan commit(s)."
                PRUNED_COMMITS=$((PRUNED_COMMITS + orphan_count))
            else
                warn "Could not prune orphan commits."
                FAILED=$((FAILED + 1))
            fi
        else
            warn "Dry run: orphan commits will not be pruned."
        fi
    else
        success "No orphan commits."
    fi

    # Default branch detection
    local default_ref
    local default_branch

    default_ref=$(git symbolic-ref refs/remotes/origin/HEAD 2>/dev/null || true)
    default_branch="${default_ref#refs/remotes/origin/}"

    if [[ -z "$default_branch" ]]; then
        default_branch=$(git config --get init.defaultBranch || echo main)
    fi

    # Inspect merged local branches
    local current_branch
    current_branch=$(git symbolic-ref --quiet --short HEAD 2>/dev/null || true)

    if [[ -n "$current_branch" ]] && git show-ref \
        --verify --quiet "refs/heads/$default_branch"; then

        local merged

        merged=$(git branch --format='%(refname:short)' \
            --merged "$default_branch")

        while IFS= read -r branch; do
            [[ -z "$branch" ]] && continue
            [[ "$branch" == "$current_branch" ]] && continue
            [[ "$branch" == "$default_branch" ]] && continue

            MERGED_BRANCHES=$((MERGED_BRANCHES + 1))

            info "Merged branch candidate: $branch"

            if [[ "$APPLY" == true ]]; then
                if git branch -d "$branch"; then
                    success "Deleted local branch: $branch"
                    DELETED_BRANCHES=$((DELETED_BRANCHES + 1))
                else
                    warn "Could not delete branch: $branch"
                    FAILED=$((FAILED + 1))
                fi
            else
                warn "Dry run: branch will not be deleted."
            fi

        done <<< "$merged"
    else
        warn "Could not determine local default branch. Skipping branch cleanup."
    fi
}

main() {
    parse_arguments "$@"

    echo
    echo "============================================================"
    echo "                  GIT REPOSITORY CLEANUP"
    echo "============================================================"

    info "Start time: $(timestamp)"
    info "Root directory: $ROOT_DIR"
    info "Stale threshold: $STALE_DAYS days"
    info "Apply changes: $APPLY"

    if ! command -v git >/dev/null 2>&1; then
        error "Git is not installed."
        exit 1
    fi

    if [[ ! -d "$ROOT_DIR" ]]; then
        error "Directory does not exist."
        exit 1
    fi

    ROOT_DIR="$(cd "$ROOT_DIR" && pwd)"

    info "Discovering repositories..."
    find_repositories

    success "Found $TOTAL repositories."

    if (( TOTAL == 0 )); then
        warn "No repositories found."
        exit 0
    fi

    if [[ "$APPLY" == true ]]; then
        warn "APPLY MODE ENABLED."
        warn "Merged local branches may be deleted."
        warn "Orphan commits will be pruned (reflog expired, git gc)."
        warn "Repository files and remote branches will not be deleted."
        echo
        read -r -p "Continue? [y/N] " confirmation

        case "$confirmation" in
            y|Y|yes|YES) ;;
            *)
                warn "Operation cancelled."
                exit 0
                ;;
        esac
    else
        info "Dry-run mode: no branches will be deleted, no commits pruned."
    fi

    local repo
    local index=0

    for repo in "${REPOSITORIES[@]}"; do
        index=$((index + 1))

        if ! inspect_repository "$repo" "$index" "$TOTAL"; then
            error "Failed to inspect $repo"
            FAILED=$((FAILED + 1))
        fi
    done

    echo
    echo "============================================================"
    echo "                 CLEANUP SUMMARY"
    echo "============================================================"
    echo "Repositories inspected : $TOTAL"
    echo "Stale repositories     : $STALE"
    echo "Dirty repositories     : $DIRTY"
    echo "Without remotes        : $NO_REMOTE"
    echo "Merged branches found  : $MERGED_BRANCHES"
    echo "Branches deleted       : $DELETED_BRANCHES"
    echo "Orphan commits found   : $ORPHAN_COMMITS"
    echo "Orphan commits pruned  : $PRUNED_COMMITS"
    echo "Failed operations      : $FAILED"
    echo "Duration               : $(elapsed)"
    echo "============================================================"

    if [[ "$APPLY" == false ]]; then
        info "Run with --apply to delete eligible merged local branches."
    fi

    (( FAILED == 0 )) || exit 1
}

main "$@"
