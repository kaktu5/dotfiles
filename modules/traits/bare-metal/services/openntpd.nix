{pkgs, ...}: {
  time.timeZone = "Europe/Warsaw";

  user'.packages = [pkgs.openntpd];

  services.openntpd.enable = true;
}
