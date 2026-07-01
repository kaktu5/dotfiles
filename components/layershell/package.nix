{
  lib,
  self,
  clang,
  libx11,
  libxcb,
  libxkbcommon,
  pkg-config,
  rustPlatform,
  vulkan-loader,
  wayland,
  wild,
  makeRustPlatform,
}: let
  inherit (lib.fileset) toSource unions;
  inherit (lib.kkts.versions) unstableVersion;
  inherit (rustPlatform) buildRustPackage;
  inherit (self) lastModified;
in
  buildRustPackage (finalAttrs: {
    pname = "layershell";
    version = unstableVersion lastModified;

    src = toSource {
      root = ./.;
      fileset = unions [./Cargo.lock ./Cargo.toml ./crates];
    };
    cargoLock = {
      lockFile = finalAttrs.src + /Cargo.lock;
      allowBuiltinFetchGit = true;
    };

    nativeBuildInputs = [clang pkg-config wild];
    buildInputs = [libx11 libxcb libxkbcommon vulkan-loader wayland];

    env = {
      NIX_DRV_VERSION = finalAttrs.version;
      RUSTFLAGS = "-Clinker=clang -Clink-arg=--ld-path=wild";
    };

    doCheck = false;

    meta.mainProgram = "layershell";
  })
