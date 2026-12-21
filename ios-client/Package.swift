// swift-tools-version: 5.9
import PackageDescription

let package = Package(
    name: "OmniSimKit",
    platforms: [.iOS(.v16), .macOS(.v13)],
    products: [
        .library(name: "OmniSimKit", targets: ["OmniSimKit"])
    ],
    targets: [
        .target(name: "OmniSimKit"),
        .testTarget(name: "OmniSimKitTests", dependencies: ["OmniSimKit"])
    ]
)
