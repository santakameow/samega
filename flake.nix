{
  inputs = {
    naersk.url = "github:nix-community/naersk/master";
    nixpkgs.url = "https://channels.nixos.org/nixpkgs-unstable/nixexprs.tar.zst";
    utils.url = "github:numtide/flake-utils";
  };

  outputs =
    {
      self,
      nixpkgs,
      utils,
      naersk,
    }:
    utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = import nixpkgs { inherit system; };
        naersk-lib = pkgs.callPackage naersk { };
        common = with pkgs; {
          nativeBuildInputs = [
            cmake
            rustPlatform.bindgenHook
          ];
          buildInputs = [
            glfw
            libx11
            libxrandr
            libclang
            wayland
          ];
          NIX_LDFLAGS = "-lX11";
        };
      in
      {
        packages.default = naersk-lib.buildPackage (
          common
          // {
            src = ./.;
            dontUseCmakeConfigure = true;
            # Raylib's CMake cache embeds absolute paths to the build directory.
            singleStep = true;
          }
        );
        devShell = pkgs.mkShell (
          common
          // {
            packages = with pkgs; [
              cargo
              rustc
              rustfmt
              pre-commit
              rustPackages.clippy
            ];
            RUST_SRC_PATH = pkgs.rustPlatform.rustLibSrc;
          }
        );
      }
    );
}
