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

    # disable root login
    users.root.hashedPassword = "!";
  };

  user' = {
    isNormalUser = true;
    uid = 1000;
    home = "/var/home";
    extraGroups = ["wheel"];
  };
}
