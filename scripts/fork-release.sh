#!/usr/bin/env bash
# Cuts and publishes personal fork releases on origin (paired with upstream's
# unmodified .github/workflows/release.yml).
#
#   scripts/fork-release.sh tag                tag & push v<Cargo.toml version> from develop (or FORK_RELEASE_BRANCH)
#   scripts/fork-release.sh publish [VERSION]  download CI draft, sign locally, verify & publish
#
# Signing always stays local via scripts/sign-release.sh (~/.minisign/verso-main.key).
set -euo pipefail
cd "$(dirname "$0")/.."

die() { echo "fork-release.sh: $*" >&2; exit 1; }
crate_version() { cargo pkgid -p verso | sed 's/.*[#@]//'; }

origin_repo() {
    local url
    url="$(git remote get-url origin 2>/dev/null)" || die "no git remote named 'origin'"
    url="${url%.git}"
    case "$url" in
    git@github.com:*) echo "${url#git@github.com:}" ;;
    https://github.com/*) echo "${url#https://github.com/}" ;;
    ssh://git@github.com/*) echo "${url#ssh://git@github.com/}" ;;
    *) die "cannot parse GitHub owner/repo from origin URL: $url" ;;
    esac
}

need_gh() {
    command -v gh >/dev/null 2>&1 || die "gh CLI is required (https://cli.github.com/)"
    gh auth status >/dev/null 2>&1 || die "gh is not logged in; run 'gh auth login'"
}

cmd_tag() {
    local version tag branch release_branch repo
    version="$(crate_version)"
    tag="v$version"
    branch="$(git rev-parse --abbrev-ref HEAD)"
    release_branch="${FORK_RELEASE_BRANCH:-develop}"
    repo="$(origin_repo)"
    [ "$branch" = "$release_branch" ] || die "switch to '$release_branch' before tagging (on '$branch'; override with FORK_RELEASE_BRANCH)"
    [ -z "$(git status --porcelain --ignore-submodules=none)" ] || die "uncommitted changes; commit first"
    [ -s "dist/release-notes/$version.txt" ] || die "write dist/release-notes/$version.txt first"
    case "$version" in
    *-*) die "$version is a pre-release version; use a fork patch offset (e.g. 0.4.103)" ;;
    esac
    git rev-parse -q --verify "refs/tags/$tag" >/dev/null && die "tag $tag already exists locally"
    git ls-remote --exit-code --tags origin "refs/tags/$tag" >/dev/null 2>&1 && die "tag $tag already exists on origin"
    git tag -a "$tag" -m "Verso $version"
    git push origin "$release_branch"
    git push origin "$tag"
    echo "==> pushed $tag to $repo; GitHub Actions (Release workflow) is building the draft release"
    echo "    watch:   gh run watch -R $repo"
    echo "    publish: scripts/fork-release.sh publish $version"
}

cmd_publish() {
    local version tag out draft repo
    version="${1:-$(crate_version)}"
    case "$version" in
    *-*) die "$version is a pre-release version; fork OTA requires a normal latest release" ;;
    esac
    need_gh
    command -v minisign >/dev/null 2>&1 || die "minisign is required (brew install minisign)"
    repo="$(origin_repo)"
    tag="v$version"
    out="target/package/$version"
    draft="$(gh release view "$tag" -R "$repo" --json isDraft -q .isDraft 2>/dev/null || true)"
    [ -n "$draft" ] || die "no GitHub release found for $tag in $repo yet (check: gh run list -R $repo --workflow=release.yml)"
    [ "$draft" = "true" ] || die "release $tag in $repo is already published"
    echo "==> downloading draft release $tag from $repo into $out"
    rm -rf "$out" && mkdir -p "$out"
    gh release download "$tag" -R "$repo" --dir "$out"
    [ -f "$out/latest.json" ] || die "downloaded draft has no latest.json"
    echo "==> signing and verifying $version"
    scripts/sign-release.sh "$version"
    echo "==> uploading signature and publishing $tag in $repo"
    gh release upload "$tag" -R "$repo" "$out/latest.json.minisig" --clobber
    gh release edit "$tag" -R "$repo" --draft=false --prerelease=false --latest
    echo "==> published $tag: $(gh release view "$tag" -R "$repo" --json url -q .url)"
    echo "==> OTA manifest: https://github.com/$repo/releases/latest/download/latest.json"
}

case "${1:-}" in
tag)
    [ "$#" -eq 1 ] || die "usage: $0 tag"
    cmd_tag
    ;;
publish)
    [ "$#" -le 2 ] || die "usage: $0 publish [VERSION]"
    cmd_publish "${2:-}"
    ;;
*)
    echo "usage: $0 <tag | publish [VERSION]>" >&2
    exit 2
    ;;
esac
