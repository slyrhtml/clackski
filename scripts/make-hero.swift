// Draws docs/media/hero.png, the README banner. Run: swift scripts/make-hero.swift
import AppKit

func rgb(_ r: Int, _ g: Int, _ b: Int, _ a: CGFloat = 1) -> NSColor {
    NSColor(red: CGFloat(r) / 255, green: CGFloat(g) / 255, blue: CGFloat(b) / 255, alpha: a)
}

let (width, height) = (1600, 560)
let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: width, pixelsHigh: height,
    bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
    colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
let context = NSGraphicsContext(bitmapImageRep: rep)!
context.imageInterpolation = .high
NSGraphicsContext.current = context

let bounds = NSRect(x: 0, y: 0, width: width, height: height)
NSBezierPath(roundedRect: bounds, xRadius: 32, yRadius: 32).addClip()
NSGradient(colors: [rgb(20, 29, 45), rgb(48, 65, 94)])!.draw(in: bounds, angle: 30)
for (x, y, d, color) in [(1000, 40, 640, rgb(77, 229, 222)), (1240, -140, 560, rgb(255, 150, 135)),
                         (900, 260, 460, rgb(250, 210, 100))] {
    NSGradient(colors: [color.withAlphaComponent(0.38), color.withAlphaComponent(0)])!
        .draw(in: NSBezierPath(ovalIn: NSRect(x: x, y: y, width: d, height: d)), relativeCenterPosition: .zero)
}

func text(_ s: String, _ size: CGFloat, _ weight: NSFont.Weight, _ color: NSColor, _ x: CGFloat, _ y: CGFloat) {
    (s as NSString).draw(at: NSPoint(x: x, y: y), withAttributes: [
        .font: NSFont.systemFont(ofSize: size, weight: weight), .foregroundColor: color,
    ])
}
text("Clackski", 128, .bold, .white, 104, 290)
text("Mechanical keyboard sounds for your Mac.", 38, .medium, rgb(255, 255, 255, 0.92), 112, 218)
text("23 real switches · 4 tones · lives in your menu bar", 30, .regular, rgb(255, 255, 255, 0.62), 112, 156)

let logo = NSImage(contentsOfFile: "assets/logopng.png")!
let shadow = NSShadow()
shadow.shadowColor = NSColor.black.withAlphaComponent(0.45)
shadow.shadowOffset = NSSize(width: 0, height: -18)
shadow.shadowBlurRadius = 40
shadow.set()
logo.draw(in: NSRect(x: 1030, y: 24, width: 520, height: 520))

try rep.representation(using: .png, properties: [:])!
    .write(to: URL(fileURLWithPath: "docs/media/hero.png"))
