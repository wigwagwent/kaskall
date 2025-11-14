let
  pkgs = import <nixpkgs> {
    config.android_sdk.accept_license = true;
  };

  androidComposition = pkgs.androidenv.composeAndroidPackages {
    platformVersions = ["33"];
    buildToolsVersions = ["33.0.2"];
    includeSources = false;
    includeEmulator = false;
    includeNDK = true;
    ndkVersions = ["25.1.8937393"];
  };

  androidSdk = androidComposition.androidsdk;

in pkgs.mkShell {
  buildInputs = with pkgs; [
    rustup
    pkg-config
    libopus
    alsa-lib
    
    # OpenSSL dependencies
    pkg-config
    openssl
    openssl.dev

    # Wayland/GUI dependencies
    wayland
    libxkbcommon
    libGL

    # Android development tools
    androidSdk
    # cargo-apk
    gradle
    cmake
    jdk17  # Required for Android builds
    clang
    lld
    llvmPackages.bintools
  ];

  LD_LIBRARY_PATH = "${pkgs.lib.makeLibraryPath [
    pkgs.wayland
    pkgs.libxkbcommon
    pkgs.libGL
  ]}";

  

  RUST_BACKTRACE = 1;

  shellHook = ''
    rustup default 1.90
    rustup component add rust-src rust-analyzer rustfmt clippy
    
    export ANDROID_HOME="${androidSdk}/libexec/android-sdk"
    export ANDROID_NDK_ROOT="${androidSdk}/libexec/android-sdk/ndk-bundle"
    #export NDK_HOME=$ANDROID_NDK_ROOT
    #export ANDROID_NDK_HOME=$ANDROID_NDK_ROOT
    
    export NDK_SYSROOT="$ANDROID_NDK_ROOT/toolchains/llvm/prebuilt/linux-x86_64/sysroot"
    
    export CC_aarch64_linux_android="$ANDROID_NDK_ROOT/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android21-clang"
    export CXX_aarch64_linux_android="$ANDROID_NDK_ROOT/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android21-clang++"
    export AR_aarch64_linux_android="$ANDROID_NDK_ROOT/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-ar"
    export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$ANDROID_NDK_ROOT/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android21-clang"
    
    export ANDROID_NDK="$ANDROID_NDK_ROOT"
    export ANDROID_PLATFORM="android-21"
    
    export GRADLE_OPTS="-Dorg.gradle.project.android.aapt2FromMavenOverride=$ANDROID_HOME/build-tools/33.0.2/aapt2"

    # Prevent Nix from wrapping the compiler
    unset NIX_CC
    unset NIX_CFLAGS_COMPILE
    unset NIX_LDFLAGS

    # Add Android targets
    rustup target add aarch64-linux-android
    rustup target add armv7-linux-androideabi
    rustup target add x86_64-linux-android

    echo "Android SDK: $ANDROID_HOME"
    echo "Android NDK: $ANDROID_NDK_ROOT"
    export PATH="$ANDROID_NDK_ROOT/toolchains/llvm/prebuilt/linux-x86_64/bin:$HOME/.cargo/bin:$PATH"
  '';
}
