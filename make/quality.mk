# Complexity ratchet, dependency leaks and profiling. Included by the root Makefile.
.PHONY: builtin-packages check check-plan complexity complexity-update deps-check packages profile profile-py

##@ Code quality

# The areas, their paths and their commands live in tools/checks/areas.py, which CI's Changes job
# reads too. The change is the working tree against the merge base with origin/master.
check: ## run the checks of every area the change touches, in order, stopping at the first failure
	$(PYTHON_BIN) -I -B tools/checks/areas.py run

check-plan: ## print, for each area, the checks the change needs or why it needs none
	$(PYTHON_BIN) -I -B tools/checks/areas.py plan

# Needs uv; CI runs it in the Workflows job. The targets and the baseline are explained in
# CONTRIBUTING.md (Complexity).
complexity: ## fail if a Rust, Python or TypeScript function is over the complexity targets and not in the baseline, worse than it, or modified while still over a target, or if any source file holds duplicate code
	tools/complexity/complexity.sh

complexity-update: ## rewrite .github/complexity-baseline.txt after a refactor or move; ACCEPT='path::function ...' records reviewed exceptions, ADOPT='prefix ...' the sources a change starts to measure
	tools/complexity/complexity.sh --update $(foreach a,$(ACCEPT),--accept '$(a)') $(foreach a,$(ADOPT),--adopt '$(a)')

# The allowed lists live in tools/deps/deps.py. The crate check needs cargo only; the wheel check
# runs when `make dist` has left a wheel in target/wheels (CI runs both).
deps-check: ## fail if a published crate has an unlisted normal dependency, or the wheel an unconditional Requires-Dist or a built-in package twice
	python3 tools/deps/deps.py crates
	@if ls $(WHEELS)/*.whl >/dev/null 2>&1; then python3 tools/deps/deps.py wheel; else echo "deps-check: no wheel in $(WHEELS), wheel check skipped (make dist builds one)"; fi

# The maps folder is the `map` folder of the pyx12 installed in the venv, found from the package
# spec without importing pyx12.
PYX12_MAPS = $(shell $(PYTHON) -I -c 'import importlib.util as u; print(u.find_spec("pyx12").submodule_search_locations[0] + "/map")' 2>/dev/null)

packages: ## write oxedi packages from pyx12 maps: MAPS='835.5010.X221.A1.xml ...' OUT=dir [SUPPLEMENTS='file ...'] [ENVELOPE=file] [BLOCKS=file] [DICTIONARY_AUTHOR=name]
	@test -n "$(MAPS)" -a -n "$(OUT)" || { echo "usage: make packages MAPS='<map files of pyx12's map folder>' OUT=<folder> [SUPPLEMENTS='<files>'] [ENVELOPE=<file>] [BLOCKS=<file>] [DICTIONARY_AUTHOR=<name>]"; exit 1; }
	@test -d "$(PYX12_MAPS)" || { echo "pyx12 is not installed in $(VENV): run make venv"; exit 1; }
	python3 -B -m tools.packages --maps "$(PYX12_MAPS)" $(foreach m,$(MAPS),--map '$(m)') --out '$(OUT)' $(foreach s,$(SUPPLEMENTS),--supplement '$(s)') $(if $(ENVELOPE),--envelope '$(ENVELOPE)') $(if $(BLOCKS),--blocks '$(BLOCKS)') $(if $(DICTIONARY_AUTHOR),--dictionary-author '$(DICTIONARY_AUTHOR)')

# The one place the arguments of the generated built-in packages are written; the Python test
# test_the_generated_built_in_packages_are_what_the_tool_regenerates runs it and compares the bytes.
# A release's maps run together, so its one dictionary holds the segments of all.
MAPS_5010 := 277.5010.X214.xml 820.5010.X218.xml 834.5010.X220.A1.xml 835.5010.X221.A1.xml 837.5010.X222.A1.xml 837Q3.I.5010.X223.A1.xml 999.5010.xml 999.5010X231.A1.xml
MAPS_4010 := 270.4010.X092.A1.xml 271.4010.X092.A1.xml 276.4010.X093.A1.xml 277.4010.X093.A1.xml 277U.4010.X070.xml 820.4010.X061.A1.xml 834.4010.X095.A1.xml 837.4010.X096.A1.xml 837.4010.X097.A1.xml 837.4010.X098.A1.xml
SPECS := crates/oxedi_core/specs
builtin-packages: ## regenerate the built-in dictionaries, transaction sets and guides that come from pyx12's maps and their supplements [OUT=dir]
	$(MAKE) packages MAPS='$(MAPS_5010)' OUT='$(or $(OUT),$(SPECS))' SUPPLEMENTS='$(wildcard tools/packages/supplements/005010-*.json)' ENVELOPE='$(SPECS)/oxedi/envelope/005010.json' BLOCKS='$(SPECS)/oxedi/blocks/005010.json'
# `oxedi/dictionary/004010` is the 835's own, a delta over the 5010 one, so the full one has another author.
	$(MAKE) packages MAPS='$(MAPS_4010)' OUT='$(or $(OUT),$(SPECS))' SUPPLEMENTS='$(wildcard tools/packages/supplements/004010-*.json)' DICTIONARY_AUTHOR=oxedi-full

##@ Profiling
# Unix only. Outputs: see CONTRIBUTING.md (Profiling).
SECONDS ?= 10
PY_PROFILE_DIR := target/profile-py
# tools/profile/py_spy_record.sh fails on a script error, a py-spy error or a missing output.
define py-spy-record
tools/profile/py_spy_record.sh $(VENV)/bin/py-spy $(1) $(PY_PROFILE_DIR)/$(2) $(PYTHON) "$(SCRIPT)" $(ARGS)
endef

profile: ## profile a core bench under a sampler: BENCH=process [SECONDS=10]; writes flamegraph.svg and top.txt under target/criterion/
	@test -n "$(BENCH)" || { echo "usage: make profile BENCH=<tokenize|engine|check|process|write|compile> [SECONDS=10]"; exit 1; }
	@stamp=$$(mktemp) && trap 'rm -f "$$stamp"' EXIT && \
	  cargo bench --locked -p oxedi_core --bench $(BENCH) -- --profile-time $(SECONDS) && \
	  written=$$(find target/criterion -path '*/profile/*' -newer "$$stamp" -type f | sort) && \
	  { test -n "$$written" || { echo "profile: the run of bench $(BENCH) wrote no profile file (the sampler reports why on stderr)"; exit 1; }; } && \
	  echo "profile: written by this run:" && echo "$$written"

profile-py: ## profile a Python script with py-spy: SCRIPT=path [ARGS='...']; writes flamegraph.svg and stacks.txt under target/profile-py/
	@test -n "$(SCRIPT)" || { echo "usage: make profile-py SCRIPT=path/to/script.py [ARGS='...']"; exit 1; }
	@test -x $(VENV)/bin/py-spy || { echo "profile-py: $(VENV)/bin/py-spy is missing; run make venv"; exit 1; }
	VIRTUAL_ENV=$(VENV) $(MATURIN) develop --uv --release --manifest-path $(PY_MANIFEST)
	mkdir -p $(PY_PROFILE_DIR) && rm -f $(PY_PROFILE_DIR)/flamegraph.svg $(PY_PROFILE_DIR)/stacks.txt
	$(call py-spy-record,flamegraph,flamegraph.svg)
	$(call py-spy-record,raw,stacks.txt)
	@echo "profile-py: wrote $(PY_PROFILE_DIR)/flamegraph.svg and $(PY_PROFILE_DIR)/stacks.txt"
