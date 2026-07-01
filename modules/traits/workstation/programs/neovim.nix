{
  flake',
  lib,
  ...
}: let
  inherit (flake'.packages) neovim-wrapper;
  inherit (lib.meta) getExe;
in {
  persistenceUser'.directories = [".local/cache/neovim" ".local/state/neovim"];

  user'.packages = [neovim-wrapper];

  hjem' = {
    environment.sessionVariables = {
      EDITOR = getExe neovim-wrapper;
      VISUAL = getExe neovim-wrapper;
    };

    xdg.mime-apps.default-applications."text/plain" = "nvim.desktop";
  };
}
