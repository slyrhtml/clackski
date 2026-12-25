// Builds assets/icon.icns from assets/logopng.png on a macOS-style tile.
// Run: swift scripts/make-icon.swift [preview.png style]
import AppKit

let logo = NSBitmapImageRep(data: try Data(contentsOf: URL(fileURLWithPath: "assets/logopng.png")))!

// Find the artwork's bounds so it can be centred whatever padding the file has.
var (minX, minY, maxX, maxY) = (logo.pixelsWide, logo.pixelsHigh, 0, 0)
for y in 0..<logo.pixelsHigh {
    for x in 0..<logo.pixelsWide where logo.colorAt(x: x, y: y)!.alphaComponent > 0.05 {
        (minX, minY, maxX, maxY) = (min(minX, x), min(minY, y), max(maxX, x), max(maxY, y))
    }
}
// Bitmap rows count from the top; drawing counts from the bottom.
let art = NSRect(x: minX, y: logo.pixelsHigh - 1 - maxY, width: maxX - minX + 1, height: maxY - minY + 1)
let image = NSImage(size: NSSize(width: logo.pixelsWide, height: logo.pixelsHigh))
image.addRepresentation(logo)

func rgb(_ r: Int, _ g: Int, _ b: Int) -> NSColor {
    NSColor(red: CGFloat(r) / 255, green: CGFloat(g) / 255, blue: CGFloat(b) / 255, alpha: 1)
}

// (bottom, top) of the tile's gradient.
let styles: [String: (NSColor, NSColor)] = [
    "cream": (rgb(250, 222, 190), rgb(255, 247, 236)),
    "slate": (rgb(32, 44, 62), rgb(70, 90, 118)),
    "sky": (rgb(170, 214, 232), rgb(232, 247, 252)),
]

func draw(_ pixels: Int, _ style: String) -> Data {
    let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: pixels, pixelsHigh: pixels,
        bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
        colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
    let context = NSGraphicsContext(bitmapImageRep: rep)!
    context.imageInterpolation = .high
    NSGraphicsContext.current = context
    let t = NSAffineTransform()
    t.scale(by: CGFloat(pixels) / 1024)
    t.concat()

    // Apple's icon grid: an 824 point tile inside 1024, with a soft shadow.
    let tile = NSBezierPath(roundedRect: NSRect(x: 100, y: 100, width: 824, height: 824),
                            xRadius: 186, yRadius: 186)
    let scale = CGFloat(pixels) / 1024
    func shadow(_ alpha: CGFloat, _ drop: CGFloat, _ blur: CGFloat) {
        let s = NSShadow()
        s.shadowColor = NSColor.black.withAlphaComponent(alpha)
        s.shadowOffset = NSSize(width: 0, height: -drop * scale)
        s.shadowBlurRadius = blur * scale
        s.set()
    }
    let (bottom, top) = styles[style]!
    NSGraphicsContext.saveGraphicsState()
    shadow(0.3, 10, 22)
    bottom.setFill()
    tile.fill()
    NSGraphicsContext.restoreGraphicsState()
    NSGradient(starting: bottom, ending: top)!.draw(in: tile, angle: 90)

    // The artwork, as large as sits comfortably on the tile.
    let fit = 690 / max(art.width, art.height)
    // Draw the whole file, offset so the artwork lands in the middle. Cropping
    // to the artwork instead would cut its shadow off in straight lines.
    let target = NSRect(x: 512 - art.midX * fit, y: 512 - art.midY * fit,
                        width: CGFloat(logo.pixelsWide) * fit, height: CGFloat(logo.pixelsHigh) * fit)
    shadow(0.25, 18, 30)
    image.draw(in: target, from: .zero, operation: .sourceOver, fraction: 1)
    return rep.representation(using: .png, properties: [:])!
}

let chosen = "cream"
let args = CommandLine.arguments
if args.count == 3 {
    try draw(512, args[2]).write(to: URL(fileURLWithPath: args[1]))
    exit(0)
}

let set = URL(fileURLWithPath: NSTemporaryDirectory()).appendingPathComponent("clackski.iconset")
try? FileManager.default.createDirectory(at: set, withIntermediateDirectories: true)
for size in [16, 32, 128, 256, 512] {
    try draw(size, chosen).write(to: set.appendingPathComponent("icon_\(size)x\(size).png"))
    try draw(size * 2, chosen).write(to: set.appendingPathComponent("icon_\(size)x\(size)@2x.png"))
}
let iconutil = Process()
iconutil.executableURL = URL(fileURLWithPath: "/usr/bin/iconutil")
iconutil.arguments = ["-c", "icns", set.path, "-o", "assets/icon.icns"]
try iconutil.run()
iconutil.waitUntilExit()
exit(iconutil.terminationStatus)
