// swift-tools-version:5.9
// SPDX-License-Identifier: AGPL-3.0-only

// CBBKit is the phone app's way to the app API's engine inside the app
// (CCbbCore's cbb_engine_*, docs/api.md), with no UI; CBBAPI is the API's
// messages, written from api/proto by api/gen.sh; CBBModel is what the
// screens read of them, the device tiles and why a device does not sync;
// CBBScreens is the shared logic of the screens (docs/screens.md). The Mac
// app shares these three, without the core: it links the library of screens/.
// The Apple Watch app runs the kit's engine on its own network. It runs
// on Linux too. The core's static library comes from ffi/bind.sh: the
// kit's tests run as swift test -Xlinker -L<its folder>.
import PackageDescription

let package = Package(
    name: "CBBKit",
    platforms: [.iOS(.v17), .macOS(.v14), .watchOS(.v10)],
    products: [
        .library(name: "CBBKit", targets: ["CBBKit"]),
        .library(name: "CBBAPI", targets: ["CBBAPI"]),
        .library(name: "CBBModel", targets: ["CBBModel"]),
        .library(name: "CBBScreens", targets: ["CBBScreens"]),
    ],
    dependencies: [
        // CryptoKit's API, on Linux too; on Apple platforms it uses CryptoKit.
        .package(url: "https://github.com/apple/swift-crypto.git", "4.0.0"..<"6.0.0"),
        // The API's messages (Protobuf), and the generator api/gen.sh runs.
        .package(url: "https://github.com/apple/swift-protobuf.git", "1.41.0"..<"2.0.0"),
    ],
    targets: [
        // The Rust core's C functions (ffi/include/cbb_core.h).
        .systemLibrary(name: "CCbbCore"),
        // The C functions of the shared screens (screens/include/cbb_screens.h).
        .systemLibrary(name: "CCbbScreens"),
        .target(name: "CBBAPI", dependencies: [
            .product(name: "SwiftProtobuf", package: "swift-protobuf"),
        ]),
        .target(name: "CBBModel", dependencies: ["CBBAPI"]),
        // Links nothing itself: its functions are in the kit's library, and the
        // Mac app names its own.
        .target(name: "CBBScreens", dependencies: ["CCbbScreens", "CBBAPI", "CBBModel"]),
        .target(name: "CBBKit", dependencies: [
            "CCbbCore",
            "CBBAPI",
            "CBBModel",
            .product(name: "Crypto", package: "swift-crypto"),
        ], linkerSettings: [
            .linkedLibrary("cbb_ffi"),
            // The Rust cbb's smart card signer (member/src/piv.rs) on a
            // Mac, in the host's library that swift test links; a static
            // library does not carry its frameworks, so the link names it.
            .linkedFramework("PCSC", .when(platforms: [.macOS])),
            // What Rust's standard library needs from the system on Linux;
            // Apple's platforms have it in libSystem.
            .linkedLibrary("m", .when(platforms: [.linux])),
            .linkedLibrary("dl", .when(platforms: [.linux])),
            .linkedLibrary("pthread", .when(platforms: [.linux])),
            .linkedLibrary("rt", .when(platforms: [.linux])),
            .linkedLibrary("util", .when(platforms: [.linux])),
            .linkedLibrary("gcc_s", .when(platforms: [.linux])),
        ]),
        .testTarget(name: "CBBKitTests", dependencies: ["CBBKit", "CBBModel", "CBBScreens"]),
    ]
)
