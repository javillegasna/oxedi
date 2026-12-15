#!/usr/bin/env bash
# Commits the folders of pages-folders.sh (and, for a release, the site's llms.txt) onto a
# gh-pages commit: builds a worktree from it, replaces each folder, removes the folders the table
# retires and commits. Nothing outside those folders and, for a release, the root llms.txt is
# touched. It never pushes: deploy-docs.sh
# pushes the local gh-pages branch after it, with the token only that push gets.
# Environment: KIND (release or dev), VERSION (release only), GITHUB_SHA, and PUSH: false (the
# default) starts from the gh-pages commit it fetches and stops after the commit in the
# temporary worktree (a dry run); local starts from the local gh-pages branch, fetches nothing,
# and moves that branch onto the commit (deploy-docs.sh).
set -euo pipefail

# shellcheck source-path=SCRIPTDIR source=pages-folders.sh
. "$(dirname "$0")/pages-folders.sh"
known=$(printf '%s\n' "${PAGES_FOLDERS[@]}" | cut -d'|' -f2)

push=${PUSH:-false}
case "$push" in
  local) base=gh-pages ;;
  false)
    git fetch origin gh-pages
    base=FETCH_HEAD
    ;;
  *)
    echo "publish-pages-folders: PUSH must be false or local, got '$push'; deploy-docs.sh pushes gh-pages" >&2
    exit 2
    ;;
esac
pages=$(mktemp -d)/gh-pages
git worktree add -B pages-folders-publish "$pages" "$base"
trap 'git worktree remove --force "$pages"' EXIT

# A retired name is checked before anything is written: it may only ever name a folder this
# table once owned, never a version of the site or a file at the root.
for name in "${PAGES_RETIRED[@]}"; do
  why=""
  if ! [[ "$name" =~ ^[a-z][a-z0-9-]*$ ]]; then
    why="is not one lower-case folder name"
  elif [ "$name" = dev ] || [ "$name" = latest ] || grep -qF -- "\"$name\"" "$pages/versions.json" 2> /dev/null; then
    why="names a version or an alias of the site"
  elif grep -qxF -- "$name" <<< "$known"; then
    why="is a folder the table publishes"
  fi
  [ -z "$why" ] || {
    echo "publish-pages-folders: PAGES_RETIRED of pages-folders.sh lists '$name', which $why; nothing was removed or published; take it out of PAGES_RETIRED" >&2
    exit 2
  }
done

paths=()
what="Viewer"
label="dev"
if [ "$KIND" = "release" ]; then
  label="$VERSION"
  # llms.txt at the site root follows `latest`, like the folders; mike only copies it into each
  # version's folder.
  cp docs/llms.txt "$pages/llms.txt"
  paths+=(llms.txt)
  what="Viewer and llms.txt"
fi
for entry in "${PAGES_FOLDERS[@]}"; do
  IFS='|' read -r source folder skipped _ built <<< "$entry"
  [ -d "$source" ] || {
    echo "publish-pages-folders: no $source to publish into $folder on gh-pages; build it first with: $built" >&2
    exit 1
  }
  # The folder for a release (keeping its dev/), its dev/ for master.
  if [ "$KIND" = "release" ]; then
    dest="$pages/$folder"
    mkdir -p "$dest"
    find "$dest" -mindepth 1 -maxdepth 1 ! -name dev -exec rm -rf {} +
  else
    dest="$pages/$folder/dev"
    rm -rf "$dest"
    mkdir -p "$dest"
  fi
  excludes=()
  read -r -a left_out <<< "$skipped"
  for path in "${left_out[@]}"; do excludes+=("--exclude=$path"); done
  tar -C "$source" "${excludes[@]}" -cf - . | tar -C "$dest" -xf -
  paths+=("$folder")
done
cd "$pages"
git add -A "${paths[@]}"
if [ "${#PAGES_RETIRED[@]}" -gt 0 ]; then git rm -r -q --ignore-unmatch -- "${PAGES_RETIRED[@]}"; fi
if git diff --cached --quiet; then
  echo "$what on gh-pages: already up to date."
else
  git commit -m "$what $label from ${GITHUB_SHA::7}"
  if [ "$push" = "local" ]; then
    git branch -f gh-pages HEAD
    echo "PUSH=local: moved the local gh-pages to $(git rev-parse --short HEAD)."
  else
    echo "PUSH=false: committed $(git rev-parse --short HEAD) locally, nothing pushed."
  fi
fi
