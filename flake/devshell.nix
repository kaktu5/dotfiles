{
  flake',
  inputs',
  lib,
  pkgs,
}: let
  inherit (flake') packages;
  inherit (inputs'.alejandra.overlays.default pkgs {}) alejandra;
  inherit (inputs'.fenix.packages.latest) rustfmt;
  inherit (inputs'.nh.packages) nh;
  inherit (inputs'.nix-secrets.packages) nix-secrets;
  inherit (lib.attrsets) attrValues;
  inherit (lib.meta) getExe';
  inherit (pkgs) mkShell;
  inherit (pkgs.lixPackageSets.latest) lix;

  selene = (pkgs.selene.overrideAttrs (old: {
    cargoBuildFlags = old.cargoBuildFlags or [] ++ ["--features=lua52"];
  })).override {robloxSupport = false;};

  tack = pkgs.tack.overrideAttrs (_: {
    patches = [../tack.patch];
  });
in
  mkShell {
    name = "dotfiles-devshell";

    inputsFrom = [packages.layershell];

    env = {
      NH_FLAKE = "/var/home/dotfiles";
      NH_NO_CHECKS = "1";
      NIX_SECRETS_NIX_EVAL_COMMAND = "${getExe' lix "nix-instantiate"} --eval --raw --expr '{{input}}'";
      NIX_SECRETS_STORAGE_PATH = "/var/home/dotfiles/secrets";
      TACK_NIX_CONF_TOKENS = "1";
    };

    packages = attrValues {
      # lua
      inherit selene;
      inherit (pkgs) lua-language-server stylua;

      # nix
      inherit alejandra nh nix-secrets tack;
      inherit (pkgs) dix nixd;

      # rust
      inherit rustfmt;
      # TODO: rust 1.100
      # inherit (pkgs) cargo clippy rust-analyzer rustc;
      inherit (pkgs) rust-analyzer;
      inherit (pkgs.rustPackages_1_100) cargo clippy rustc;

      # toml
      inherit (pkgs) tombi;
    };
  }
