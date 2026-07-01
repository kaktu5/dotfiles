{
  config,
  inputs',
  lib,
  ...
}: let
  inherit (config.kkts.meta) userName;
  inherit (inputs'.nixos-core) nixosModules packages;
  inherit (lib.modules) mkAliasOptionModule;
  inherit (lib.options) mkOption;
  inherit (lib.types) str;

  storePath = ["system" "nixos-core" "persistence" "stores" cfg.store];

  cfg = config.kkts.persistence;
in {
  imports = [
    nixosModules.nixos-core
    (mkAliasOptionModule ["persistence'"] storePath)
    (mkAliasOptionModule ["persistenceUser'"] (storePath ++ ["users" userName]))
  ];

  options.kkts.persistence.store = mkOption {type = str;};

  config = {
    system.nixos-core = {
      enable = true;

      package = packages.nixos-core.override {
        withInitScript = false;
        withStage1 = false;
      };

      # TODO:
      # components.bootloaderInstaller.enable = true;

      persistence.enable = true;
    };

    persistence'.commonMountOptions = ["x-gdu.hide" "x-gvfs-hide"];
  };
}
