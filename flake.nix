{
  outputs = {self}: let
    inputs = import ./.tack;

    lib = import ./lib {inherit inputs self;};
    inherit (lib.kkts.flake) mapSystems selectSystem;
  in
    mapSystems ["aarch64-linux" "x86_64-linux"] (system: let
      flake' = self // {packages = self.packages.${system};};
      inputs' = inputs |> selectSystem system ["legacyPackages" "packages"];

      pkgs = inputs'.nixpkgs.legacyPackages;
    in {
      devShells.default = import ./flake/devshell.nix {inherit flake' inputs' lib pkgs;};

      formatter = import ./flake/formatter.nix {inherit inputs' lib pkgs;};

      packages = import ./flake/packages.nix {inherit inputs lib pkgs self;};
    })
    // {
      inherit lib;

      nixosConfigurations = import ./hosts {inherit lib;};

      overlays = {
        ktu5 = pkgs: _: {
          ktu5 = import ./flake/packages.nix {inherit inputs lib pkgs self;};
        };
        default = self.overlays.ktu5pkgs;
      };
    };
}
