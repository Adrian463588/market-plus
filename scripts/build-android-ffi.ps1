$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
Set-Location $repoRoot

$env:CARGO_HTTP_CAINFO = $env:SSL_CERT_FILE
$env:CARGO_HTTP_CHECK_REVOKE = "false"

# 1. Build host FFI library and generate Kotlin UniFFI bindings
cargo build -p market-plus-ffi --release
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

New-Item -ItemType Directory -Force -Path "apps/mobile/shared/src/androidMain/kotlin", "apps/mobile/androidApp/src/main/jniLibs/arm64-v8a" | Out-Null
cargo run -p market-plus-ffi --bin uniffi-bindgen -- generate `
  --library target/release/market_plus_ffi.dll `
  --config crates/ffi/uniffi.toml `
  --language kotlin `
  --out-dir apps/mobile/shared/src/androidMain/kotlin
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

# 2. Cross-compile libmarket_plus_ffi.so for Android arm64-v8a and x86_64
$ndkBin = "$env:ANDROID_HOME\ndk\27.0.12077973\toolchains\llvm\prebuilt\windows-x86_64\bin"
New-Item -ItemType Directory -Force -Path "apps/mobile/androidApp/src/main/jniLibs/x86_64" | Out-Null

$env:CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER = "$ndkBin\aarch64-linux-android29-clang.cmd"
$env:CC_aarch64_linux_android = "$ndkBin\aarch64-linux-android29-clang.cmd"
$env:CXX_aarch64_linux_android = "$ndkBin\aarch64-linux-android29-clang++.cmd"
$env:AR_aarch64_linux_android = "$ndkBin\llvm-ar.exe"

cargo build -p market-plus-ffi --target aarch64-linux-android --release
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Copy-Item "target/aarch64-linux-android/release/libmarket_plus_ffi.so" `
  "apps/mobile/androidApp/src/main/jniLibs/arm64-v8a/libmarket_plus_ffi.so" -Force

$env:CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER = "$ndkBin\x86_64-linux-android29-clang.cmd"
$env:CC_x86_64_linux_android = "$ndkBin\x86_64-linux-android29-clang.cmd"
$env:CXX_x86_64_linux_android = "$ndkBin\x86_64-linux-android29-clang++.cmd"
$env:AR_x86_64_linux_android = "$ndkBin\llvm-ar.exe"

cargo build -p market-plus-ffi --target x86_64-linux-android --release
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Copy-Item "target/x86_64-linux-android/release/libmarket_plus_ffi.so" `
  "apps/mobile/androidApp/src/main/jniLibs/x86_64/libmarket_plus_ffi.so" -Force
Write-Output "Built libmarket_plus_ffi.so for arm64-v8a and x86_64 successfully."
