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
        # rustToolchain = inputs'.fenix.packages.combine [
        #   inputs'.fenix.packages.complete
        #   inputs'.fenix.packages.targets."wasm32-unknown-unknown".complete
        # ];
        fnx = inputs'.fenix.packages;
        rustToolchain = fnx.combine [
          fnx.complete.cargo
          fnx.complete.clippy
          fnx.complete.rust-src
          fnx.complete.rustc
          fnx.complete.rustfmt
          fnx.targets.wasm32-unknown-unknown.latest.rust-std
        ];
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

            rustToolchain
            inputs'.fenix.packages.rust-analyzer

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
              rustToolchain # This is weird, i need rustc to be on the library path in order for rust-analyzer to work, why?!, i also need the whole toolchain here for cargo to find the cranelift backend
            ];
          };

          processes = {
          };

          #languages.rust = {
          #  enable = true;
          #  # channel = "beta";
          #  toolchain = rustToolchain;
          #  components = [
          #    "rustc-codegen-cranelift-preview"
          #    "rustc"
          #    "cargo"
          #    "clippy-preview"
          #    "rustfmt"
          #  ];
          #};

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
