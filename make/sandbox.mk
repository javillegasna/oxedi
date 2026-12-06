# The sandbox: runs a command over this checkout in a throwaway container with no network, with the
# tools of flake.nix (tools/sandbox/README.md says how). Included by the root Makefile.
.PHONY: sandbox sandbox-pr sandbox-check sandbox-clean

##@ Sandbox
# -B: the host Python writes no __pycache__ into the checkout.
SANDBOX_PY := $(PYTHON_BIN) -I -B tools/sandbox/sandbox.py
# The dev shell of flake.nix: default, viewer or wasm.
TOOLS ?= default

# CMD and TARGET reach the runner as variables, so no quoting layer is added to them.
sandbox: export SANDBOX_CMD := $(CMD)
sandbox: ## run CMD over this checkout in the sandbox; changes come back as a patch (CMD="make gates" [TOOLS=viewer|wasm])
	@$(SANDBOX_PY) run --root '$(CURDIR)' --tools '$(TOOLS)'

sandbox-pr: export SANDBOX_TARGET := $(or $(TARGET),make gates)
sandbox-pr: ## test pull request PR in the sandbox, from a clone in its storage (PR=N [TARGET="make py-test"] [TOOLS=viewer])
	@$(SANDBOX_PY) pr --root '$(CURDIR)' --tools '$(TOOLS)' --pr '$(PR)'

sandbox-check: ## prove the run phase's isolation from inside it: every line of tools/sandbox/check.sh says ok
	@$(MAKE) --no-print-directory sandbox CMD='bash tools/sandbox/check.sh "$(HOME)"'

sandbox-clean: ## remove this checkout's sandbox storage (ALL=1: the whole store and the Nix volume)
	@$(SANDBOX_PY) clean --root '$(CURDIR)' $(if $(ALL),--all)
