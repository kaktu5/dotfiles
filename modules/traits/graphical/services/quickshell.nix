{
  config,
  flake',
  lib,
  pkgs,
  ...
}: let
  inherit (flake'.packages) quickshell-config;
  inherit (lib.kkts.systemd) mkGraphicalTargetService;
  inherit (lib.meta) getExe;
  inherit (pkgs) quickshell;

  quickshellConfig = quickshell-config.override {
    inherit (config.kkts) theme;
    inherit (config.kkts.hardware) monitors;
  };
in {
  persistenceUser'.directories = [".local/cache/quickshell"];

  hjem'.systemd.services.quickshell = mkGraphicalTargetService {
    environment = {
      QS_CONFIG_PATH = quickshellConfig;
      QS_DISABLE_FILE_WATCHER = "1";
      QS_NO_RELOAD_POPUP = "1";
    };

    serviceConfig = {
      ExecStart = getExe quickshell;
      Slice = "graphical.slice";
    };
  };
}
