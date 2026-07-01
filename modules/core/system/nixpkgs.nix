{
  flake,
  lib,
  pkgs,
  ...
}: let
  inherit (flake.overlays) ktu5;
in {
  nixpkgs = {
    config = {
      allowAliases = false;
      allowUnfree = true;
    };

    overlays = [
      ktu5
    ];
  };
}
