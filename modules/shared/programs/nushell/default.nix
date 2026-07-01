{
  config,
  pkgs,
  ...
}: let
  inherit (config.kkts.programs.nushell) finalConfig;
  inherit (pkgs) nushell;
in {
  imports = [./completions.nix ./config.nix ./prompt];

  persistenceUser'.files = [".config/nushell/history.sqlite3" ".config/nushell/history.sqlite3-wal"];

  environment.shells = [nushell];
  user'.shell = nushell;

  hjem'.xdg.config.files."nushell/config.nu".text = finalConfig;
}
