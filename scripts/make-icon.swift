// Draws assets/icon.icns: a frosted keycap. Run: swift scripts/make-icon.swift
import AppKit

let set = URL(fileURLWithPath: NSTemporaryDirectory()).appendingPathComponent("clackski.iconset")
try? FileManager.default.createDirectory(at: set, withIntermediateDirectories: true)

func rounded(_ r: NSRect, _ radius: CGFloat) -> NSBezierPath {
    NSBezierPath(roundedRect: r, xRadius: radius, yRadius: radius)
}

func draw(_ pixels: Int) -> Data {
    let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: pixels, pixelsHigh: pixels,
        bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
        colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
    NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
    let t = NSAffineTransform()
    t.scale(by: CGFloat(pixels) / 1024)
    t.concat()

    let tile = rounded(NSRect(x: 100, y: 100, width: 824, height: 824), 185)
    NSGradient(starting: NSColor(white: 0.20, alpha: 1), ending: NSColor(white: 0.40, alpha: 1))!
        .draw(in: tile, angle: 90)
    // Keycap: the sides, then the top face sitting a little higher.
    NSColor(white: 0.62, alpha: 1).setFill()
    rounded(NSRect(x: 252, y: 228, width: 520, height: 520), 110).fill()
    NSGradient(starting: NSColor(white: 0.86, alpha: 1), ending: NSColor(white: 0.98, alpha: 1))!
        .draw(in: rounded(NSRect(x: 292, y: 318, width: 440, height: 410), 80), angle: 90)
    // Three strokes of "clack" in the accent colour.
    NSColor(red: 1, green: 0.55, blue: 0.25, alpha: 1).setStroke()
    for (from, to) in [((430, 450), (430, 596)), ((512, 450), (560, 582)), ((594, 450), (652, 530))] {
        let line = NSBezierPath()
        line.move(to: NSPoint(x: from.0, y: from.1))
        line.line(to: NSPoint(x: to.0, y: to.1))
        line.lineWidth = 46
        line.lineCapStyle = .round
        line.stroke()
    }
    return rep.representation(using: .png, properties: [:])!
}

for size in [16, 32, 128, 256, 512] {
    try draw(size).write(to: set.appendingPathComponent("icon_\(size)x\(size).png"))
    try draw(size * 2).write(to: set.appendingPathComponent("icon_\(size)x\(size)@2x.png"))
}
let iconutil = Process()
iconutil.executableURL = URL(fileURLWithPath: "/usr/bin/iconutil")
iconutil.arguments = ["-c", "icns", set.path, "-o", "assets/icon.icns"]
try iconutil.run()
iconutil.waitUntilExit()
exit(iconutil.terminationStatus)
