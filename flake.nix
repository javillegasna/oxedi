{
  # The tools `make sandbox` runs with: one nixpkgs revision, plus rust-overlay for the exact Rust
  # channel and components of rust-toolchain.toml. Each shell carries one Rust toolchain, since two
  # on PATH break the wasm build.
  description = "oxedi development tools";
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/c555305170f8bdcc9d420912c04cdf3d6d61d08c";
    rust-overlay.url = "github:oxalica/rust-overlay";
    rust-overlay.inputs.nixpkgs.follows = "nixpkgs";
  };
  outputs = { self, nixpkgs, rust-overlay }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs { inherit system; overlays = [ rust-overlay.overlays.default ]; };
      toolchain = (builtins.fromTOML (builtins.readFile ./rust-toolchain.toml)).toolchain;
      rust = targets: pkgs.rust-bin.stable.${toolchain.channel}.minimal.override {
        extensions = toolchain.components; inherit targets;
      };
      browsers = pkgs.playwright-driver.browsers-chromium;
      # pip-audit asks its own interpreter's pip about the environment; the wrapper gives it one
      # without putting pip-audit's packages on every interpreter's path.
      pip-audit = pkgs.writeShellScriptBin "pip-audit" ''
        PYTHONPATH=${pkgs.python3Packages.pip}/${pkgs.python3.sitePackages} exec ${pkgs.pip-audit}/bin/pip-audit "$@"
      '';
      shell = name: targets: extra: env: pkgs.mkShell ({
        inherit name;
        # python313 comes first, so `python3` is 3.13.
        packages = [
          (rust targets) pkgs.python313 pkgs.python311 pkgs.uv pkgs.gcc pkgs.git pkgs.gnumake
          pkgs.cargo-deny pip-audit
        ] ++ extra;
        # Native wheels from PyPI load libstdc++ from here.
        LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath [ pkgs.stdenv.cc.cc.lib ];
        UV_PYTHON_DOWNLOADS = "never";
        # The certificates TLS checks against, since the run image carries none; set by the hook,
        # since nix print-dev-env leaves SSL_CERT_FILE out of the variables it prints. The python
        # setup hook's PYTHONPATH would reach every interpreter and venv, and its _PYTHON_*
        # variables would retag the wheels maturin builds.
        shellHook = ''
          export SSL_CERT_FILE=${pkgs.cacert}/etc/ssl/certs/ca-bundle.crt
          unset PYTHONPATH _PYTHON_HOST_PLATFORM _PYTHON_SYSCONFIGDATA_NAME
        '';
      } // env);
    in {
      devShells.${system} = {
        default = shell "oxedi" [ ] [ ] { };
        viewer = shell "oxedi-viewer" [ "wasm32-unknown-unknown" ]
          [ pkgs.nodejs_24 pkgs.bun pkgs.wasm-bindgen-cli_0_2_129 pkgs.binaryen ]
          {
            PLAYWRIGHT_BROWSERS_PATH = "${browsers}";
            PLAYWRIGHT_SKIP_VALIDATE_HOST_REQUIREMENTS = "1";
            # The browser tests launch this binary, whatever revision the pinned Playwright expects.
            OXEDI_CHROMIUM_EXECUTABLE = "${browsers}/chromium-${pkgs.playwright-driver.browsersJSON.chromium.revision}/chrome-linux64/chrome";
          };
        # emcc builds missing cache libraries under /tmp, since the store is read-only.
        wasm = shell "oxedi-wasm" [ "wasm32-unknown-emscripten" ] [ pkgs.emscripten ] { };
      };
    };
}
