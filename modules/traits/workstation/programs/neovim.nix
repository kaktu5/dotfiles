{
  flake,
  inputs,
  lib,
  pkgs,
  ...
}: let
  inherit (lib.meta) getExe;
  inherit (pkgs) callPackage;

  package = callPackage (flake + /components/neovim-wrapper/package.nix) {inherit inputs lib;};
in {
  persistenceUser'.directories = [".local/cache/neovim" ".local/state/neovim"];

  user'.packages = [package];

  hjem' = {
    environment.sessionVariables = {
      EDITOR = getExe package;
      VISUAL = getExe package;
    };

    xdg.mime-apps.default-applications."text/plain" = "nvim.desktop";
  };
}
