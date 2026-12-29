{
  description = "A feature-rich TUI RSS Reader based on the news-flash library";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  };

  outputs =
    {
      self,
      nixpkgs,
      ...
    }:
    let
      version = "2.0.1";
      eilmeldungFor =
        pkgs:
        pkgs.callPackage (import ./nix/package.nix {
          inherit version;
          src = self;
        }) { };
      eachSupportedSystem = nixpkgs.lib.genAttrs nixpkgs.lib.systems.flakeExposed;
      eachPkgs = f: eachSupportedSystem (system: f nixpkgs.legacyPackages.${system});
    in
    {
      overlays.default = final: prev: {
        eilmeldung = self.packages.${final.stdenv.hostPlatform.system}.default;
      };

    }
    // builtins.mapAttrs (_: eachPkgs) {
      formatter = pkgs: pkgs.nixfmt;

      packages = pkgs: rec {
        default = eilmeldungFor pkgs;
        eilmeldung = default;
      };

      devShells = pkgs: {
        default = (eilmeldungFor pkgs).overrideAttrs (old: {
          nativeBuildInputs = [
            pkgs.cargo
            pkgs.rustc
            pkgs.rust-analyzer
            pkgs.clippy
            pkgs.rustfmt
          ];
        });
      };
    };
}
