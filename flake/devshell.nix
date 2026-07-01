{
  inputs',
  lib,
  pkgs,
}: let
  inherit (inputs'.alejandra.overlays.default pkgs {}) alejandra;
  # inherit (inputs'.fenix.packages.latest) rustfmt;
  inherit (inputs'.nh.packages) nh;
  inherit (inputs'.nix-secrets.packages) nix-secrets;
  inherit (inputs'.tack.packages) tack;
  inherit (lib.attrsets) attrValues;
  inherit (lib.meta) getExe';
  inherit (pkgs) mkShell;
  inherit (pkgs.lixPackageSets.latest) lix;

  # TODO: remove after 586088 gets merged
  toolchain = inputs'.fenix.packages.latest.withComponents ["cargo" "clippy" "rust-src" "rustc" "rustfmt"];
in
  mkShell {
    name = "dotfiles-devshell";

    env = {
      NH_FLAKE = "/var/home/dotfiles";
      NH_NO_CHECKS = "1";
      NIX_SECRETS_NIX_EVAL_COMMAND = "${getExe' lix "nix-instantiate"} --eval --raw --expr '{{input}}'";
      NIX_SECRETS_STORAGE_PATH = "/var/home/dotfiles/secrets";
      QS_CONFIG_PATH = "/var/home/dotfiles/components/quickshell-config";
      TACK_NIX_CONF_TOKENS = "1";
    };

    packages = attrValues {
      # nix
      inherit alejandra nh nix-secrets tack;
      inherit (pkgs) dix nixd;

      # qml
      inherit (pkgs) quickshell;
      inherit (pkgs.qt6) qtdeclarative;

      # rust
      # inherit rustfmt;
      # inherit (pkgs) cargo clippy rust-analyzer rustc;
      inherit toolchain;

      # toml
      inherit (pkgs) tombi;
    };
  }
