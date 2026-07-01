{pkgs, ...}: {
  persistenceUser'.directories = [".config/mozilla/firefox" ".local/cache/mozilla/firefox"];

  user'.packages = [pkgs.firefox];
}
