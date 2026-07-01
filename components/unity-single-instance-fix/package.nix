{
  lib,
  self,
  stdenv,
}: let
  inherit (lib.fileset) toSource;
  inherit (lib.kkts.versions) unstableVersion;
in
  stdenv.mkDerivation {
    pname = "unity-single-instance-fix";
    version = unstableVersion self.lastModified;

    src = toSource {
      root = ./.;
      fileset = ./shim.c;
    };

    buildPhase = ''
      runHook preBuild
      $CC -shared -fPIC -O2 -Wall -Wextra shim.c -o libunity-single-instance-fix.so -ldl
      runHook postBuild
    '';

    installPhase = ''
      runHook preInstall
      install -Dm755 libunity-single-instance-fix.so $out/lib/libunity-single-instance-fix.so
      runHook postInstall
    '';

    meta = {
      description = "LD_PRELOAD shim for the single-instance bug in Unity games older than 5.4.0";
      platforms = ["x86_64-linux"];
    };
  }
