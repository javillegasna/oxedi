#!/usr/bin/env bash
# The folders gh-pages holds beside the versions mike manages, as data for
# publish-pages-folders.sh, which writes them, and deploy-docs.sh, which checks them. Sourced, never run.
#
# Each folder holds what the `latest` release published and, in its dev/, what master published. A
# line is five fields separated by `|`:
#   source   the built folder, from the repository root
#   folder   its folder on gh-pages
#   skipped  paths of the source that are not published, as tar --exclude takes them
#   holds    paths under the folder that a published copy must hold (globs)
#   built    the make target that builds the source
# shellcheck disable=SC2034 # read by the scripts that source this file
PAGES_FOLDERS=(
  "build/oxedi-viewer|oxedi-viewer||oxedi-viewer.js engine/duckdb/duckdb-browser-base.worker.js engine/duckdb/duckdb-base.wasm engine/extensions/*/wasm_eh/oxedi.duckdb_extension.wasm|make duckdb-wasm ui-site-build"
)
# Folders an earlier table published and this one does not: every publish removes each from
# gh-pages, whole. A name is one lower-case folder at the root; a folder of the table above, a
# version or an alias of versions.json, `dev` and `latest` are refused.
PAGES_RETIRED=(viewer)
