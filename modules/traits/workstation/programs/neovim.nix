{
  flake',
  lib,
  ...
}: let
  inherit (flake'.packages) neovim-wrapper;
  inherit (lib.attrsets) genAttrs;
  inherit (lib.meta) getExe;
in {
  persistenceUser'.directories = [".local/cache/neovim" ".local/state/neovim"];

  user'.packages = [neovim-wrapper];

  hjem' = {
    environment.sessionVariables = {
      EDITOR = getExe neovim-wrapper;
      VISUAL = getExe neovim-wrapper;
    };

    xdg.mime-apps.default-applications =
      (_: "nvim.desktop")
      |> genAttrs [
        "application/x-desktop"
        "text/markdown"
        "text/plain"
      ];
  };
}
