{
  inputs = {
    nixpkgs.url = "https://flakehub.com/f/NixOS/nixpkgs/0.1";
    crane.url = "https://flakehub.com/f/ipetkov/crane/0.24.0";
    flake-utils.url = "https://flakehub.com/f/numtide/flake-utils/0.1.104";
  };

  outputs = {
    nixpkgs,
    crane,
    flake-utils,
    ...
  }:
    flake-utils.lib.eachDefaultSystem (
      system: let
        pkgs = import nixpkgs {inherit system;};
        craneLib = crane.mkLib pkgs;
      in {
        devShells.default = craneLib.devShell {
          packages = with pkgs; [
            rust-analyzer
            clippy
            taplo
            lldb

            # Fast linker and C compiler
            mold
            clang

            # Development tooling
            cargo-watch
            cargo-expand
            cargo-audit
            sqlx-cli
            pre-commit

            pkg-config
            openssl
          ];

          RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";
        };
      }
    );
}
