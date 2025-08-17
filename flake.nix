{
  description = "Prompt Improver - AI-powered prompt enhancement tool";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay.url = "github:oxalica/rust-overlay";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, rust-overlay, flake-utils, ... }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs {
          inherit system overlays;
        };
        
        rustToolchain = pkgs.rust-bin.stable.latest.default.override {
          extensions = [ "rust-src" "rust-analyzer" ];
        };

        nativeBuildInputs = with pkgs; [
          rustToolchain
          pkg-config
          cmake
        ];

        buildInputs = with pkgs; [
          # Graphics and windowing
          libxkbcommon
          libGL
          vulkan-loader
          
          # Wayland
          wayland
          wayland-protocols
          libxkbcommon
          
          # X11
          xorg.libX11
          xorg.libXcursor
          xorg.libXrandr
          xorg.libXi
          
          # System tray support
          libappindicator-gtk3
          
          # Clipboard
          xorg.libxcb
          
          # Global hotkeys
          xdotool
          
          # SSL/TLS for reqwest
          openssl
          
          # Font rendering
          fontconfig
          freetype
          
          # Desktop notifications
          libnotify
        ];

      in
      {
        devShells.default = pkgs.mkShell {
          inherit buildInputs nativeBuildInputs;
          
          shellHook = ''
            echo "🚀 Prompt Improver Development Environment"
            echo "   Rust: $(rustc --version)"
            echo "   Cargo: $(cargo --version)"
            echo ""
            echo "Commands:"
            echo "  cargo run    - Run the application"
            echo "  cargo build  - Build the application"
            echo "  cargo test   - Run tests"
            echo ""
            export RUST_BACKTRACE=1
            export RUST_LOG=prompt_improver=debug
          '';

          LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath buildInputs;
          PKG_CONFIG_PATH = "${pkgs.openssl.dev}/lib/pkgconfig";
        };

        packages.default = pkgs.rustPlatform.buildRustPackage {
          pname = "prompt-improver";
          version = "0.1.0";
          
          src = ./.;
          
          cargoLock = {
            lockFile = ./Cargo.lock;
          };
          
          inherit nativeBuildInputs buildInputs;
          
          # Tests require display
          doCheck = false;
        };

        apps.default = flake-utils.lib.mkApp {
          drv = self.packages.${system}.default;
        };
      });
}