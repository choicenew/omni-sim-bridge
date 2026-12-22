# Supported Platforms (iOS, Android, macOS, Linux, Windows)

OmniSIM Bridge uses a **single zero-dependency Rust core** (`shared-core/`) and a **single Flutter UI** (`app-flutter/`) so every major mobile and desktop platform shares the exact same protocol, routing, SMS/OTP, local SIP registrar, and eSIM (`lpac`) logic.

## Platform Matrix

| Platform | Shared Core (`shared-core/`) | UI (`app-flutter/` / Native) | Native OS Capabilities |
| --- | --- | --- | --- |
| **iOS** | `aarch64-apple-ios` (`libomnisim_ffi.a` / `.xcframework`) | `app-flutter/` **or** native `ios/Tether.xcodeproj` | CallKit (`ios/Tether/Calls/CallController.swift`), PushKit, AVAudioSession, CoreBluetooth, Live Activities |
| **Android** | `aarch64-linux-android` (`libomnisim_ffi.so`) | `app-flutter/` **or** native `android/` | Telecom, dual-SIM SMS, Shizuku `UserService` audio bridge (`android/helper`), BLE GATT |
| **macOS** | `aarch64-apple-darwin` / `x86_64-apple-darwin` (`libomnisim_ffi.dylib`) | `app-flutter/` (`flutter build macos`) | Local SIP/VoWLAN/Relay client, desktop SMS/OTP, `lpac` CLI USB/PC-SC eSIM management |
| **Linux** (incl. Debian / OpenStick / OpenWrt) | `x86_64-unknown-linux-gnu` / `aarch64-unknown-linux-gnu` (`libomnisim_ffi.so`) + `adapters/debian/omnisim-daemon` | `app-flutter/` (`flutter build linux`) or headless daemon | ModemManager / QMI / AT, `lpac` CLI eSIM, `ip xfrm`, systemd / OpenWrt `procd`, DDNS |
| **Windows** | `x86_64-pc-windows-msvc` (`omnisim_ffi.dll`) | `app-flutter/` (`flutter build windows`) | Local SIP/VoWLAN/Relay client, desktop SMS/OTP, `lpac.exe` USB/PC-SC eSIM management |

## Building the Rust Core (`omnisim-ffi`) per Platform

```bash
cd shared-core

# Linux / macOS / Windows host build & test
cargo test --workspace
cargo build --workspace --release

# Cross-compile examples (install target once via `rustup target add <triple>`)
cargo build -p omnisim-ffi --release --target aarch64-apple-ios
cargo build -p omnisim-ffi --release --target aarch64-apple-darwin
cargo build -p omnisim-ffi --release --target aarch64-linux-android
cargo build -p omnisim-ffi --release --target x86_64-unknown-linux-gnu
cargo build -p omnisim-ffi --release --target x86_64-pc-windows-msvc
```

The C-ABI header is at [`shared-core/crates/omnisim-ffi/include/omnisim.h`](../shared-core/crates/omnisim-ffi/include/omnisim.h).
