{
  config,
  pkgs,
  ...
}: let
  inherit (config.kkts.meta) userName;
  inherit (config.users.users.${userName}) home;
  inherit (pkgs) bacon;
  inherit (pkgs.writers) writeTOML;

  CARGO_HOME = "${home}/.local/share/cargo";
in {
  persistence.users.${userName}.directories = [".local/share/cargo"];

  users.users.${userName}.packages = [bacon];

  hjem.users.${userName} = {
    environment.sessionVariables = {inherit CARGO_HOME;};

    xdg = {
      config.files."bacon/prefs.toml" = {
        generator = writeTOML "bacon-prefs.toml";
        value = {
          jobs.lint = {
            command = ["cargo" "clippy" "--all-targets" "--" "-D" "warnings"];
            needs_stdout = false;
          };

          keybindings.l = "job:lint";
        };
      };

      data.files."cargo/config.toml" = {
        generator = writeTOML "cargo-config.toml";
        value = {
          alias.lint = "clippy --all-targets -- -D warnings";

          cache.auto-clean-frequency = "1 week";
        };
      };
    };
  };
}
