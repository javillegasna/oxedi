# Documentation site

How the documentation site is built, tested and deployed. The rule for the two README files is in
the [contributor guide](https://github.com/javillegasna/oxedi/blob/master/CONTRIBUTING.md#documentation).

The site is built with MkDocs Material from `mkdocs.yml` and `docs/`. Its tools live in
`docs/requirements.txt`, in their own environment (`.venv-docs`), never in the package.

```bash
make docs         # strict build into site/: a broken link or a page outside the navigation fails
make docs-serve   # preview at http://127.0.0.1:8000
make release      # build the DuckDB extension once; the SQL examples load it
make docs-test    # run every python and sql block of docs/**/*.md and README.md
```

The API reference under `docs/reference/api/` is generated from the installed package and its type stub;
write a symbol's documentation in its docstring, not in the page.

`make docs-test` runs the blocks of a page in order, in one namespace (Python) or one DuckDB
connection (SQL), inside a temporary directory that holds `remittance.835`, `remittance-4010.835`, `claims.837`, `billed.837`, `payments.835` and `payments-partial.835` (these two kept in `docs/tests/files/`), `big.835`, `a.835`,
`b.835`, `remits/*.835` and `remittances/*.835` (copies of the files under
`crates/oxedi_core/tests/fixtures/`), and `packages/oxedi/**` (copies of the shipped package files). A
block that cannot run carries a comment on the line right before its fence, with a reason; the run
lists every skipped block:

```text
<!-- docs-test: skip needs the reader's own tables -->
```

Use it for blocks that need something the runner cannot provide (a network, an orchestrator,
dbt templating), and when the equivalent runs elsewhere on the page, say so in the reason. A
`python` or `sql` block without the marker must run.

To add a page, put it in `docs/` and in the `nav` of `mkdocs.yml`; the strict build rejects a
page outside the navigation.

## Deploy

`.github/workflows/docs.yml` publishes with `mike` to the `gh-pages` branch. A push to `master`
that changes what the site or the viewer is built from (the `paths` of the workflow) publishes
`dev` (titled "dev (unreleased)"). A final tag `vX.Y.Z` publishes version `X.Y` and moves the `latest` alias, which
the site root redirects to. Pre-release tags and `duckdb-v*` tags publish nothing. Pull requests
only build the site (the Docs job in `ci.yml`). To publish a release that was tagged before the workflow existed, run "Docs deploy" manually
from `master` with the `version` input (`X.Y`, for example `0.5`); it also moves `latest`.
The same workflow publishes one folder next to the versions, once and outside the folders `mike`
manages: `oxedi-viewer/`, the UI package's bundle with its engine under `engine/`
(`make duckdb-wasm ui-site-build`, about 37 MB, so no version holds a copy). A push to `master`
puts it in its `dev/`, and a final tag (or the manual run) that moves `latest` puts it in the
folder itself, which keeps its `dev/`. `.github/scripts/pages-folders.sh` lists what is published
that way: the built folder, its folder on `gh-pages`, what is left out and the files a published
copy must hold. Its `PAGES_RETIRED` names the folders an earlier table published (none today):
every publish removes them from `gh-pages`, and refuses a name that is a version, an alias or
anything but one folder at the root. The deploy then checks that `versions.json`, every version
directory and every copy of the folder, with those files, are on `gh-pages`, and that the retired
folders are gone.
Never commit to `gh-pages` by hand.

## The viewer page

`docs/start/viewer.md` mounts `<oxedi-viewer>` with the template `docs/overrides/viewer.html`,
which loads the bundle and gives the element its `engine-base`, both from one folder at the site's
root, above the versions. `extra.viewer` of `mkdocs.yml` is the one place that names it: `folder`
(`oxedi-viewer/`) and `subfolder`, empty for the latest release's copy. The deploy of `dev` sets
`OXEDI_DOCS_VIEWER_SUBFOLDER=dev/`, so the `dev` pages load master's copy, and it ends by checking
that the page it published loads a bundle that is on `gh-pages`.

`make docs` and `make docs-serve` build the page without that folder, so the page shows the line
that says the viewer has not loaded. To see it work, run the browser test, which serves the built
site and the built folder together as `gh-pages` lays them out, opens the page in Chromium and
loads the sample on the real engine:

```bash
make sandbox CMD="make duckdb-wasm" TOOLS=wasm                                   # once per worktree
make sandbox CMD="make docs ui-site-build docs-viewer-test" TOOLS=viewer
```
