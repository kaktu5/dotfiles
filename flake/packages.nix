{
  inputs,
  lib,
  pkgs,
  self,
}: let
  inherit (lib.customisation) callPackageWith;
  inherit (lib.filesystem) packagesFromDirectoryRecursive;
  inherit (lib.fixedPoints) fix;
in
  fix (final: let
    callPackage = callPackageWith (pkgs // final // {inherit inputs lib self;});
  in
    (packagesFromDirectoryRecursive {inherit callPackage; directory = ../pkgs;})
    // (packagesFromDirectoryRecursive {inherit callPackage; directory = ../components;}))
