{
  description = "Spherical Harmonic Thingy";
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-25.05";
    flake-parts.url = "github:hercules-ci/flake-parts";
    systems.url = "github:nix-systems/default";
    devenv.url = "github:cachix/devenv";
    fenix.url = "github:nix-community/fenix/monthly";
    fenix.inputs.nixpkgs.follows = "nixpkgs";
    flake-utils.url = "github:numtide/flake-utils";
    crane = {
      url = "github:ipetkov/crane";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = inputs:
    inputs.flake-parts.lib.mkFlake {inherit inputs;} {
      systems = import inputs.systems;
      imports = [
        inputs.devenv.flakeModule
      ];
      perSystem = {
        pkgs,
        self',
        inputs',
        ...
      }: let
        #rustToolchain = inputs'.fenix.packages.targets."x86_64-unknown-linux-musl".stable;
        rustToolchain = inputs'.fenix.packages.complete;

        craneTools = (inputs.crane.mkLib inputs'.nixpkgs-old.legacyPackages).overrideToolchain (_: rustToolchain.toolchain);

        wsSource = craneTools.cleanCargoSource ./.;

        fileSetForCrate = crate:
          pkgs.lib.fileset.toSource {
            root = ./.;
            fileset = pkgs.lib.fileset.unions [
              ./Cargo.toml
              ./Cargo.lock
              #(craneLib.fileset.commonCargoSources ./crates/my-common)
              #(craneLib.fileset.commonCargoSources ./crates/my-workspace-hack)
              (craneTools.fileset.commonCargoSources crate)
              (pkgs.lib.fileset.fileFilter (file: file.hasExt "wgsl") crate)
            ];
          };

        commonArgs = {
          src = wsSource;
          strictDeps = true;

          buildInputs = [
            pkgs.wayland
            pkgs.alsa-lib
            pkgs.systemd # udev
          ];

          nativeBuildInputs =
            [
              pkgs.pkg-config
            ]
            ++ pkgs.lib.optionals pkgs.stdenv.isDarwin [
              # Additional darwin specific inputs can be set here
              #pkgs.libiconv
            ];

          # Additional environment variables can be set directly
          # MY_CUSTOM_VAR = "some value";
          #CARGO_BUILD_TARGET = "x86_64-unknown-linux-musl";
          #CARGO_BUILD_RUSTFLAGS = "-C target-feature=+crt-static";
        };
      in {
        packages.testFHSShell = pkgs.buildFHSEnv {
          name = "test-fhs-shell";
          runScript = "bash";
        };

        devenv.shells.default = {
          packages = [
            # Bevy Build Deps
            pkgs.systemd # udev
            pkgs.alsa-lib
            pkgs.vulkan-loader
            pkgs.vulkan-validation-layers
            pkgs.egl-wayland
            pkgs.libglvnd
            pkgs.wayland
            pkgs.renderdoc

            pkgs.cargo-watch
            pkgs.cargo-expand
            pkgs.samply

            # Bevy runtime Deps
          ];

          env = {
            #RUSTFLAGS = "-C link-arg=-fuse-ld=${pkgs.mold}/bin/mold";
            VK_LAYER_PATH = "${pkgs.vulkan-validation-layers}/share/vulkan/explicit_layer.d";
            LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath [
              pkgs.xorg.libX11
              pkgs.xorg.libXcursor
              pkgs.xorg.libXi
              pkgs.xorg.libxkbfile
              pkgs.libxkbcommon
              pkgs.libglvnd
              pkgs.vulkan-loader
              pkgs.alsa-lib
              pkgs.systemd # udev
              pkgs.libglvnd
              pkgs.wayland
              pkgs.egl-wayland
              pkgs.renderdoc
              rustToolchain.toolchain # This is weird, i need rustc to be on the library path in order for rust-analyzer to work, why?!, i also need the whole toolchain here for cargo to find the cranelift backend
            ];
          };

          processes = {
          };

          languages.rust = {
            enable = true;
            # channel = "beta";
            toolchain = rustToolchain;
            components = [
              "rustc-codegen-cranelift-preview"
              "rustc"
              "cargo"
              "clippy-preview"
              "rustfmt"
            ];
          };

          scripts.watch-doc.exec = ''
            # https://benjamincongdon.me/blog/2018/08/22/Live-Refreshing-Cargo-Docs/

            ${pkgs.nodePackages.browser-sync}/bin/browser-sync start --ss target/doc -s target/doc --directory &
            ${pkgs.cargo-watch}/bin/cargo-watch -s 'cargo doc && ${pkgs.nodePackages.browser-sync}/bin/browser-sync reload'
          '';

          enterShell = ''
            echo
            echo "=================================="
            echo "Helper scripts:"
            echo
            echo "watch-doc    To run rustdoc and browsersync"
            echo "=================================="
          '';
        };
      };
    };
}
