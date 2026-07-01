{
  inputs',
  lib,
  pkgs,
}: let
  inherit (inputs'.alejandra.overlays.default pkgs {}) alejandra;
  inherit (inputs'.fenix.packages.latest) rustfmt;
  inherit (lib.attrsets) attrValues;
  inherit (pkgs) writeShellApplication;
in
  writeShellApplication {
    name = "dotfiles-nix3-fmt-wrapper";

    runtimeInputs = attrValues {
      inherit alejandra rustfmt;
      inherit (pkgs) fd mdformat stylua tombi;
      inherit (pkgs.qt6) qtdeclarative;
    };

    runtimeEnv.RUST_LOG = "warn";

    text = ''
      fd "$@" -t f -e lua -X stylua
      fd "$@" -t f -e md -X mdformat
      fd "$@" -t f -e nix -E .tack/default.nix -X alejandra --quiet
      fd "$@" -t f -e qml -E Config.qml -x qmlformat --inplace
      fd "$@" -t f -e rs -X rustfmt
      fd "$@" -t f -e toml -X tombi format --quiet
    '';
  }
