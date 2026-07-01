{lib, ...}: {
  security.nix-secrets.enable = lib.mkForce false;

  user'.initialPassword = "nix";

  kkts.boot.loader = "limine";

  system.stateVersion = "26.11";
}
