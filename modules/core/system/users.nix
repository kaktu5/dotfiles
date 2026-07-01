{
  config,
  lib,
  ...
}: let
  inherit (config.kkts.meta) userName;
  inherit (lib.lists) singleton;
  inherit (lib.modules) mkAliasOptionModule;
in {
  imports = singleton <| mkAliasOptionModule ["user'"] ["users" "users" userName];

  users = {
    mutableUsers = false;

    defaultUserShell = "/run/current-system/sw/bin/nologin";

    users = {
      # disable root login
      root.hashedPassword = "!";

      ${userName} = {
        isNormalUser = true;
        uid = 1000;
        home = "/var/home";
        extraGroups = ["wheel"];
      };
    };
  };
}
