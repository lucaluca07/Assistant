// swift-tools-version: 5.9
import PackageDescription

let package = Package(
    name: "NGAViewer",
    platforms: [
        .macOS(.v13)
    ],
    products: [
        .executable(
            name: "NGAViewer",
            targets: ["NGAViewer"]
        )
    ],
    dependencies: [
        .package(url: "https://github.com/scinfu/SwiftSoup.git", from: "2.7.0")
    ],
    targets: [
        .executableTarget(
            name: "NGAViewer",
            dependencies: [.product(name: "SwiftSoup", package: "SwiftSoup")],
            path: "NGAViewer"
        )
    ]
)
