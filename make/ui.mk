# UI package (ui/, @oxedi/ui). Included by the root Makefile; the package runs the engine as
# DuckDB-WASM with the oxedi extension, which make duckdb-wasm builds.
.PHONY: ui-bun-version ui-install ui-build ui-test ui-engine-test ui-storybook ui-bundle-check ui-tokens-check ui-try-build ui-try ui-site-build ui-storybook-serve

##@ UI
# ui/.bun-version is the one place Bun's version is written: CI's setup-bun reads it, and every
# target that runs Bun first compares it with the bun on PATH, so the sandbox's viewer shell and CI
# cannot drift apart unnoticed.
UI_BUN_VERSION_FILE := ui/.bun-version
UI_BUNDLE           := ui/dist/oxedi-viewer.js
# 400 KiB, gzipped.
UI_BUNDLE_LIMIT     := 409600

ui-bun-version: ## fail unless bun --version is the version ui/.bun-version names
	@want=$$(cat $(UI_BUN_VERSION_FILE)); have=$$(bun --version 2>/dev/null); \
	  test -n "$$have" || { echo "ui-bun-version: no bun on PATH; install Bun $$want ($(UI_BUN_VERSION_FILE)), or run the target in make sandbox TOOLS=viewer"; exit 1; }; \
	  test "$$have" = "$$want" || { echo "ui-bun-version: $(UI_BUN_VERSION_FILE) names Bun $$want but bun --version is $$have; run Bun $$want, or edit $(UI_BUN_VERSION_FILE) when the sandbox's viewer shell moved to $$have (CI reads the file too)"; exit 1; }

# The only target that reaches the network; the sandbox's fetch phase runs the same install.
ui-install: ui-bun-version ## install ui/ from its lockfile, running no package script
	cd ui && bun install --frozen-lockfile --ignore-scripts

ui-build: ui-bun-version ## build ui/dist/oxedi-viewer.js, its type declarations and manifest
	cd ui && bun run build

ui-test: ui-bun-version ## type-check every TypeScript file of ui/, then run its stories in Chromium and its unit tests
	cd ui && bun run typecheck
	cd ui && bun run test --project storybook --project units

# Fails target $(1) unless the wasm shell has built the extension, which the engine loads.
define need-duckdb-wasm
@test -f $(DUCKDB_WASM) || { echo "$(1): no $(DUCKDB_WASM); build it first with: make sandbox CMD=\"make duckdb-wasm\" TOOLS=wasm"; exit 1; }
endef

# The engine's files are served under /engine/ by ui/engine-files.ts, the extension from build/.
ui-engine-test: ui-bun-version ## boot DuckDB-WASM with the built oxedi extension in Chromium (run in make sandbox TOOLS=viewer)
	$(call need-duckdb-wasm,ui-engine-test)
	cd ui && bun run test --project engine

# The catalog is built into build/, which the sandbox keeps, so ui-storybook-serve serves what was
# checked. The built stylesheet that holds the tokens keeps light-dark() as written: lowered, every
# colour is fixed at :root, so neither a panel's data-theme nor a page's color-scheme would change it.
UI_STORYBOOK := build/ui-storybook
ui-storybook: ui-bun-version ## build the story catalog into build/ui-storybook, with light-dark() kept (run in make sandbox TOOLS=viewer)
	cd ui && bun run build-storybook -o ../$(UI_STORYBOOK)
	@files=$$(grep -rlF -e '--ox-surface:' $(UI_STORYBOOK) --include='*.css' --include='*.js'); \
	  test -n "$$files" || { echo "ui-storybook: no built file of $(UI_STORYBOOK) defines --ox-surface; the preview must load ui/src/tokens.css"; exit 1; }; \
	  bad=$$({ grep -LF 'light-dark(' $$files; grep -lF -e '--lightningcss-' $$files; } | sort -u | paste -sd ' ' -); \
	  test -z "$$bad" || { echo "ui-storybook: $$bad lowers light-dark() of the tokens; set the browsers that support it as the CSS target (ui/browsers.ts) in every build of ui/"; exit 1; }

# Standard library only: it needs neither Bun nor the engine.
ui-tokens-check: ## fail when a colour pair of ui/src/tokens.css is under its WCAG contrast minimum
	$(PYTHON_BIN) -I -B tools/tokens/check_tokens.py

# The package ships one self-contained file that opens no connection. Only top-level files count.
ui-bundle-check: ## fail unless ui/dist holds one bundle with no network API and no view whose flag is off, under 409,600 bytes gzipped
	@test -f $(UI_BUNDLE) || { echo "ui-bundle-check: no $(UI_BUNDLE); run make ui-build first"; exit 1; }
	@extra=$$(find ui/dist -maxdepth 1 -type f -name '*.js' ! -name oxedi-viewer.js | sort | paste -sd ' ' -); \
	  test -z "$$extra" || { echo "ui-bundle-check: ui/dist holds JavaScript beside the bundle: $$extra; the package ships one file, so make the build emit only $(UI_BUNDLE) (ui/vite.config.ts) and remove the rest"; exit 1; }
	@! grep -qF -e '--lightningcss-' $(UI_BUNDLE) || { echo "ui-bundle-check: $(UI_BUNDLE) lowers light-dark(); set the CSS target to the browsers that support it (ui/browsers.ts)"; exit 1; }
	@found=$$(grep -oE 'fetch\(|XMLHttpRequest|WebSocket|sendBeacon' $(UI_BUNDLE) | sort -u | paste -sd ' ' -); \
	  test -z "$$found" || { echo "ui-bundle-check: $(UI_BUNDLE) names a network API: $$found; the element must open no connection, so remove the code that brings it in"; exit 1; }
	@for flag in $$(grep -oE '"[a-z0-9-]+": *false' ui/src/flags.json | sed -E 's/^"([a-z0-9-]+)".*/\1/'); do \
	  ! grep -qF "oxedi-$$flag" $(UI_BUNDLE) || { echo "ui-bundle-check: $(UI_BUNDLE) holds oxedi-$$flag though its flag is off in ui/src/flags.json; a view behind a flag is defined on first use and cut by its constant in ui/src/oxedi-viewer/views/index.ts"; exit 1; }; \
	done
	@gz=$$(gzip -9 -c $(UI_BUNDLE) | wc -c); \
	  test $$gz -le $(UI_BUNDLE_LIMIT) || { echo "ui-bundle-check: $(UI_BUNDLE) is $$gz bytes gzipped, over the limit of $(UI_BUNDLE_LIMIT); shrink the bundle, or raise UI_BUNDLE_LIMIT in make/ui.mk when the growth is wanted"; exit 1; }; \
	  echo "ui-bundle-check: $(UI_BUNDLE) $$gz bytes gzipped (limit $(UI_BUNDLE_LIMIT)), one file, no network API"

# Serves a folder the sandbox kept under build/ from the host, as the sandbox opens no port: $(1) the
# target, $(2) the folder, $(3) the port, $(4) what it holds, $(5) how and $(6) by which target it is made.
define serve-kept
@dir=$$($(SANDBOX_PY) kept --root '$(CURDIR)')/$(2); \
  test -f "$$dir/index.html" || { echo "$(1): no $(4) in $$dir; $(5) it first with: make sandbox CMD=\"make $(6)\" TOOLS=viewer"; exit 1; }; \
  echo "$(1): open http://127.0.0.1:$(3)/ (Ctrl-C stops it)"; \
  $(PYTHON_BIN) -I -B -m http.server $(3) --bind 127.0.0.1 --directory "$$dir"
endef

# The page that tries the element is assembled into build/ and served from there.
UI_TRY_PORT := 8002
ui-try-build: ui-build ## assemble a page with the element and the engine into build/ui-try (run in make sandbox TOOLS=viewer)
	$(call need-duckdb-wasm,ui-try-build)
	cd ui && bun assemble.ts ../build/ui-try try/index.html

ui-try: ## serve the page ui-try-build assembled in the sandbox at http://127.0.0.1:8002 (on the host)
	$(call serve-kept,ui-try,ui-try,$(UI_TRY_PORT),page,assemble,ui-try-build)

# What the documentation site publishes once, outside its versions: the bundle and its engine, a
# matched pair with no page of its own. The site's page mounts the element from this folder.
UI_SITE := build/oxedi-viewer
ui-site-build: ui-build ## assemble the bundle and the engine into build/oxedi-viewer, the folder the docs site publishes (run in make sandbox TOOLS=viewer)
	$(call need-duckdb-wasm,ui-site-build)
	cd ui && bun assemble.ts ../$(UI_SITE)

# Its stories run on in-memory ports; a file of your own opened on the real engine needs the extension
# (make duckdb-wasm) built before ui-storybook, which then copies it into the catalog.
UI_STORYBOOK_PORT := 6006
ui-storybook-serve: ## serve the story catalog ui-storybook built in the sandbox at http://127.0.0.1:6006 (on the host)
	$(call serve-kept,ui-storybook-serve,ui-storybook,$(UI_STORYBOOK_PORT),catalog,build,ui-storybook)
