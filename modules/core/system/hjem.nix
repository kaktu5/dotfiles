{
  config,
  inputs,
  lib,
  ...
}: let
  inherit (config.kkts.meta) userName;
  inherit (config.users.users.${userName}) home;
  inherit (inputs.hjem.nixosModules) hjem;
  inherit (lib.modules) mkAliasOptionModule;
in {
  imports = [hjem (mkAliasOptionModule ["hjem'"] ["hjem" "users" userName])];

  hjem = {
    clobberByDefault = true;

    users.${userName}.directory = home;
  };
}
