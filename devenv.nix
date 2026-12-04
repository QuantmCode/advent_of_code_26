{ pkgs, ... }:
{
  languages.rust.enable = true;

  languages.rust.channel = "stable";
  treefmt = {
    enable = false;
    config = {
      projectRootFile = "devenv.nix";
      programs = {
        rustfmt.enable = true;
      };
    };
  };
  packages = with pkgs; [
    rust-analyzer
    cargo-watch
  ];

  enterShell = ''
    echo "Rust development environment loaded!"
    cargo --version
  '';
}
