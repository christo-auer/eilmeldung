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
      package =
        {
          lib,
          rustPlatform,
          pkg-config,
          aws-lc,
          sqlite,
          tzdata,
        }:

        rustPlatform.buildRustPackage rec {
          pname = "eilmeldung";
          version = "2.0.1";
          src = self;

          nativeBuildInputs = [
            pkg-config
          ];

          buildInputs = [
            aws-lc
            sqlite
          ];

          cargoLock = {
            lockFile = "${src}/Cargo.lock";
          };

          nativeCheckInputs = [
            tzdata
          ];

          meta = {
            description = "Feature-rich TUI RSS Reader based on the news-flash library";
            homepage = "https://github.com/christo-auer/eilmeldung";
            license = lib.licenses.gpl3Plus;
            #maintainers = with lib.maintainers [ christo-auer ];
            mainProgram = "eilmeldung";
          };
        };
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
        default = pkgs.callPackage package { };
        eilmeldung = default;
      };

      devShells = pkgs: {
        default = (pkgs.callPackage package { }).overrideAttrs (old: {
          nativeBuildInputs =
            (old.nativeBuildInputs or [ ])
            ++ (with pkgs; [
              rust-analyzer
              clippy
              rustfmt
            ]);
          cargoDeps = null; # prevent crates from being instantiated in nix store
        });
      };
    };
}
