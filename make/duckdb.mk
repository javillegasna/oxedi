# DuckDB extension (crates/oxedi_duckdb). Included by the root Makefile.
.PHONY: configure_ci set_duckdb_version set_duckdb_tag set_duckdb_repository debug release test_debug test_release duckdb-oracle duckdb-version-check
.PHONY: wasm_eh duckdb-wasm duckdb-wasm-emscripten-check duckdb-wasm-size-check duckdb-wasm-size-record duckdb-wasm-test

##@ DuckDB extension (names fixed by DuckDB CI)
# DuckDB's community CI runs set_duckdb_version, configure_ci, release (or debug) and
# test_release (or test_debug) from the repository root and uploads
# build/<type>/extension/oxedi/oxedi.duckdb_extension, so each target delegates to the crate's
# extension-ci-tools Makefile and the build copies its artifact to that path here.
# These names are fixed by that CI: release, debug, test_release and test_debug build and test the
# DuckDB extension only; Python releases go through dist, publish and tag.
configure_ci: ## DuckDB extension: create the test venv and record platform and version
	$(MAKE) -C $(EXT_DIR) configure_ci

set_duckdb_version: ## DuckDB extension: no-op for C API extensions (called by DuckDB's CI)
	$(MAKE) -C $(EXT_DIR) set_duckdb_version

set_duckdb_tag: ## DuckDB extension: no-op for C API extensions (called by DuckDB's CI)
	$(MAKE) -C $(EXT_DIR) set_duckdb_tag

set_duckdb_repository: ## DuckDB extension: no-op for C API extensions (called by DuckDB's CI)
	$(MAKE) -C $(EXT_DIR) set_duckdb_repository

release: ## DuckDB extension (not a Python release; see dist/publish/tag): build oxedi.duckdb_extension (release) into build/release/extension/oxedi
	$(MAKE) -C $(EXT_DIR) release
	@$(PYTHON_BIN) -c "import pathlib, shutil; d = pathlib.Path('build/release/extension/$(EXT_NAME)'); d.mkdir(parents=True, exist_ok=True); shutil.copyfile('$(EXT_DIR)/build/release/extension/$(EXT_NAME)/$(EXT_NAME).duckdb_extension', d / '$(EXT_NAME).duckdb_extension')"

debug: ## DuckDB extension: build oxedi.duckdb_extension (debug) into build/debug/extension/oxedi
	$(MAKE) -C $(EXT_DIR) debug
	@$(PYTHON_BIN) -c "import pathlib, shutil; d = pathlib.Path('build/debug/extension/$(EXT_NAME)'); d.mkdir(parents=True, exist_ok=True); shutil.copyfile('$(EXT_DIR)/build/debug/extension/$(EXT_NAME)/$(EXT_NAME).duckdb_extension', d / '$(EXT_NAME).duckdb_extension')"

test_release: ## DuckDB extension: run its SQLLogicTests against the release build
	$(MAKE) -C $(EXT_DIR) test_release

test_debug: ## DuckDB extension: run its SQLLogicTests against the debug build
	$(MAKE) -C $(EXT_DIR) test_debug

duckdb-version-check: ## fail unless the community descriptor's version equals the extension crate's version
	@d=$$(sed -n 's/^  version: *\(.*\)$$/\1/p' $(EXT_DIR)/description.yml | head -n 1); \
	test "$$d" = "$(DUCKDB_VERSION)" || { echo "duckdb-version-check: $(EXT_DIR)/description.yml has version $$d but $(EXT_DIR)/Cargo.toml has $(DUCKDB_VERSION)"; exit 1; }

duckdb-oracle: py-dev ## DuckDB extension: compare read_x12 with oxedi.parse_file on every sample and fixture, and check the native rows DuckDB-WASM is compared with
	$(MAKE) -C $(EXT_DIR) test_oracle ORACLE_PYTHON=$(abspath $(PYTHON))

##@ DuckDB extension for DuckDB-WASM (run in make sandbox TOOLS=wasm)
DUCKDB_WASM_TOOL := $(PYTHON_BIN) -I crates/oxedi_duckdb/scripts/duckdb_wasm.py
DUCKDB_WASM_DIR := build/wasm_eh/extension/$(EXT_NAME)
DUCKDB_WASM := $(DUCKDB_WASM_DIR)/$(EXT_NAME).duckdb_extension.wasm

# The ci-tools' wasm_eh target with nothing downloaded: their configure step installs the test
# venv from the network, which a wasm build does not use, so check_configure is skipped (-o) and
# their Python steps, standard library only, run on PYTHON_BIN. The native platform file is set
# aside and put back, or the wasm_eh one removed, whether the build passes or fails: a native build
# that read wasm_eh would carry the wrong platform. -j1, since the goals run in the order given.
# DuckDB's community CI runs `make wasm_eh` from the repository root, so the name is fixed by it.
# Where rustup manages the toolchain, the pinned one may lack the wasm target.
wasm_eh: ## DuckDB extension: build it for DuckDB-WASM into build/wasm_eh/extension/oxedi (name fixed by DuckDB CI)
	mkdir -p $(EXT_DIR)/configure $(DUCKDB_WASM_DIR)
	@if command -v rustup >/dev/null 2>&1; then rustup target add wasm32-unknown-emscripten; fi
	@p=$(EXT_DIR)/configure/platform.txt; if [ -f $$p ]; then mv $$p $$p.native; fi; \
	$(MAKE) -j1 -C $(EXT_DIR) -o check_configure DUCKDB_PLATFORM=wasm_eh PYTHON_VENV_BIN=$(PYTHON_BIN) \
	  platform extension_version release move_wasm_extension; s=$$?; \
	rm -f $$p; if [ -f $$p.native ]; then mv $$p.native $$p; fi; exit $$s
	cp $(EXT_DIR)/$(DUCKDB_WASM) $(DUCKDB_WASM)

duckdb-wasm: duckdb-wasm-emscripten-check wasm_eh ## DuckDB extension: check the Emscripten version, then build it for DuckDB-WASM (wasm_eh)

duckdb-wasm-emscripten-check: ## fail unless emcc is the Emscripten version DuckDB's extension-ci-tools pin
	$(DUCKDB_WASM_TOOL) emscripten

duckdb-wasm-size-check: ## fail when the built wasm extension, gzipped, grew more than allowed over crates/oxedi_duckdb/wasm-size.txt
	$(DUCKDB_WASM_TOOL) size $(DUCKDB_WASM)

duckdb-wasm-size-record: ## record the built wasm extension's gzipped size in crates/oxedi_duckdb/wasm-size.txt
	$(DUCKDB_WASM_TOOL) record $(DUCKDB_WASM)

# The wasm shell leaves the extension in build/, which the viewer shell's runs share.
duckdb-wasm-test: ## DuckDB extension: read every fixture and sample in DuckDB-WASM in headless Chromium and compare with the native rows (run in make sandbox TOOLS=viewer)
	@test -f $(DUCKDB_WASM) || { echo "duckdb-wasm-test: no $(DUCKDB_WASM); build it first with: make sandbox CMD=\"make duckdb-wasm\" TOOLS=wasm"; exit 1; }
	node ui/tests/duckdb-wasm/run.mjs $(DUCKDB_WASM)
