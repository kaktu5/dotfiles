{config, ...}: let
  inherit (config.networking) hostName;
in {
  security.nix-secrets.recipientAliases.${hostName} = "age1hpw9kjwzsa92cr4573z72766srf2pk3t72ycdpd2n5ph7a4dh3zqfpmg80";

  user'.initialPassword = "nix";

  system.stateVersion = "26.11";
}
