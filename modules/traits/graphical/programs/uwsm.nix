{
  config,
  lib,
  ...
}: let
  inherit (config.hjem.users.${userName}.environment) sessionVariables;
  inherit (config.kkts.meta) userName;
  inherit (lib.strings) concatMapAttrsStringSep escapeShellArg;
in {
  hjem'.xdg.config.files."uwsm/env".text =
    sessionVariables |> concatMapAttrsStringSep "\n" (n: v: "export ${n}=${escapeShellArg v}");
}
