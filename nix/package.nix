{ src, version }:

{
  lib,
  rustPlatform,
  pkg-config,
  aws-lc,
  sqlite,
  tzdata,
}:

rustPlatform.buildRustPackage {
  pname = "eilmeldung";
  inherit version src;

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
}
