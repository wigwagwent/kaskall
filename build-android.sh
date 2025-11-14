# Build Rust library for all Android architectures
echo "Building Rust libraries..."
export CARGO_NDK_PLATFORM=33
cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 \
    build --lib --release

# Create output directory structure
mkdir -p target/android-libs/{arm64-v8a,armeabi-v7a,x86_64}

# Copy .so files to Android project structure
cp target/aarch64-linux-android/release/libsnailcall.so target/android-libs/arm64-v8a/
cp target/armv7-linux-androideabi/release/libsnailcall.so target/android-libs/armeabi-v7a/
cp target/x86_64-linux-android/release/libsnailcall.so target/android-libs/x86_64/

echo "Building APK..."
cd android
./gradlew assembleDebug

echo "APK built at: android/app/build/outputs/apk/debug/app-debug.apk"
adb install -r app/build/outputs/apk/debug/app-debug.apk


