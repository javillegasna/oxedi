# UI package (ui/, @oxedi/ui). Included by the root Makefile after viewer.mk, whose wasm target
# builds the module the package imports.
.PHONY: ui-bun-version ui-install ui-build ui-test ui-storybook ui-bundle-check ui-tokens-check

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

ui-build: wasm ui-bun-version ## build ui/dist/oxedi-viewer.js, its type declarations and manifest
	cd ui && bun run build

ui-test: wasm ui-bun-version ## run the package's stories as browser tests in Chromium
	cd ui && bun run test

ui-storybook: wasm ui-bun-version ## build the story catalog into ui/dist/storybook
	cd ui && bun run build-storybook

# Standard library only: it needs neither Bun nor the wasm module.
ui-tokens-check: ## fail when a colour pair of ui/src/tokens.css is under its WCAG contrast minimum
	$(PYTHON_BIN) -I -B tools/tokens/check_tokens.py

# The package ships one self-contained file that opens no connection. Only top-level files count, so
# the catalog in ui/dist/storybook does not.
ui-bundle-check: ## fail unless ui/dist holds one bundle with no network API, under 409,600 bytes gzipped
	@test -f $(UI_BUNDLE) || { echo "ui-bundle-check: no $(UI_BUNDLE); run make ui-build first"; exit 1; }
	@extra=$$(find ui/dist -maxdepth 1 -type f -name '*.js' ! -name oxedi-viewer.js | sort | paste -sd ' ' -); \
	  test -z "$$extra" || { echo "ui-bundle-check: ui/dist holds JavaScript beside the bundle: $$extra; the package ships one file, so make the build emit only $(UI_BUNDLE) (ui/vite.config.ts) and remove the rest"; exit 1; }
	@found=$$(grep -oE 'fetch\(|XMLHttpRequest|WebSocket|sendBeacon' $(UI_BUNDLE) | sort -u | paste -sd ' ' -); \
	  test -z "$$found" || { echo "ui-bundle-check: $(UI_BUNDLE) names a network API: $$found; the element must open no connection, so remove the code that brings it in"; exit 1; }
	@gz=$$(gzip -9 -c $(UI_BUNDLE) | wc -c); \
	  test $$gz -le $(UI_BUNDLE_LIMIT) || { echo "ui-bundle-check: $(UI_BUNDLE) is $$gz bytes gzipped, over the limit of $(UI_BUNDLE_LIMIT); shrink the bundle, or raise UI_BUNDLE_LIMIT in make/ui.mk when the growth is wanted"; exit 1; }; \
	  echo "ui-bundle-check: $(UI_BUNDLE) $$gz bytes gzipped (limit $(UI_BUNDLE_LIMIT)), one file, no network API"
