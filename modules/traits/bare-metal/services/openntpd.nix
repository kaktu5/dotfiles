{pkgs, ...}: {
  time.timeZone = "Europe/Warsaw";

  environment.systemPackages = [pkgs.openntpd];

  services.openntpd.enable = true;
}
