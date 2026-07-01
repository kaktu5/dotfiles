{pkgs, ...}: let
  inherit (pkgs) kicad;
in {
  persistenceUser'.directories = [".config/kicad" ".local/cache/kicad" ".local/share/kicad"];

  user'.packages = [kicad];
}
