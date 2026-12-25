// Draws the README header and release banner into docs/media/.
// Run from the repo root: swift scripts/make-hero.swift
import AppKit

func rgb(_ r: Int, _ g: Int, _ b: Int, _ a: CGFloat = 1) -> NSColor {
    NSColor(red: CGFloat(r) / 255, green: CGFloat(g) / 255, blue: CGFloat(b) / 255, alpha: a)
}

/// Draws a picture using top-left coordinates and writes it as a PNG.
func render(_ width: Int, _ height: Int, _ path: String, _ body: (CGFloat, CGFloat) -> Void) throws {
    let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: width, pixelsHigh: height,
        bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
        colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
    let base = NSGraphicsContext(bitmapImageRep: rep)!
    base.cgContext.translateBy(x: 0, y: CGFloat(height))
    base.cgContext.scaleBy(x: 1, y: -1)
    NSGraphicsContext.current = NSGraphicsContext(cgContext: base.cgContext, flipped: true)
    NSGraphicsContext.current!.imageInterpolation = .high
    let bounds = NSRect(x: 0, y: 0, width: width, height: height)
    NSBezierPath(roundedRect: bounds, xRadius: 28, yRadius: 28).addClip()
    body(CGFloat(width), CGFloat(height))
    try rep.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: path))
}

func attributed(_ s: String, _ size: CGFloat, _ weight: NSFont.Weight, _ color: NSColor,
                kern: CGFloat = 0) -> NSAttributedString {
    NSAttributedString(string: s, attributes: [
        .font: NSFont.systemFont(ofSize: size, weight: weight), .foregroundColor: color, .kern: kern,
    ])
}

func centred(_ text: NSAttributedString, _ middle: CGFloat, _ top: CGFloat) {
    text.draw(at: NSPoint(x: middle - text.size().width / 2, y: top))
}

func image(_ path: String, _ rect: NSRect, radius: CGFloat = 0) {
    NSGraphicsContext.saveGraphicsState()
    if radius > 0 { NSBezierPath(roundedRect: rect, xRadius: radius, yRadius: radius).addClip() }
    NSImage(contentsOfFile: path)!.draw(in: rect, from: .zero, operation: .sourceOver,
                                        fraction: 1, respectFlipped: true, hints: nil)
    NSGraphicsContext.restoreGraphicsState()
}

/// Logo and name side by side, centred on `middle`.
func lockup(_ middle: CGFloat, _ top: CGFloat, _ size: CGFloat) {
    let name = attributed("Clackski", size, .heavy, rgb(240, 244, 248), kern: -1)
    let mark = size * 1.7
    let left = middle - (mark + 6 + name.size().width) / 2
    image("assets/logopng.png", NSRect(x: left, y: top - (mark - name.size().height) / 2,
                                       width: mark, height: mark))
    name.draw(at: NSPoint(x: left + mark + 6, y: top))
}

/// The small "tag + phrase" pill above a headline.
func pill(_ middle: CGFloat, _ top: CGFloat, _ tag: String, _ phrase: String) {
    let t = attributed(tag, 22, .semibold, rgb(12, 34, 38))
    let p = attributed(phrase, 22, .medium, .white)
    let tagWidth = t.size().width + 36
    let width = tagWidth + p.size().width + 34
    let x = middle - width / 2
    rgb(255, 255, 255, 0.08).setFill()
    NSBezierPath(roundedRect: NSRect(x: x, y: top, width: width, height: 52), xRadius: 26, yRadius: 26).fill()
    rgb(77, 229, 222).setFill()
    NSBezierPath(roundedRect: NSRect(x: x + 5, y: top + 5, width: tagWidth, height: 42),
                 xRadius: 21, yRadius: 21).fill()
    t.draw(at: NSPoint(x: x + 5 + (tagWidth - t.size().width) / 2, y: top + 12))
    p.draw(at: NSPoint(x: x + tagWidth + 19, y: top + 12))
}

func glow(_ x: CGFloat, _ y: CGFloat, _ d: CGFloat, _ color: NSColor) {
    NSGradient(colors: [color, color.withAlphaComponent(0)])!.draw(
        in: NSBezierPath(ovalIn: NSRect(x: x - d / 2, y: y - d / 2, width: d, height: d)),
        relativeCenterPosition: .zero)
}

// The header: dark at the top, through the logo's teal, fading to near white.
try render(1800, 1451, "docs/media/hero.png") { w, h in
    NSGradient(colorsAndLocations: (rgb(9, 12, 18), 0), (rgb(11, 16, 26), 0.3), (rgb(22, 58, 84), 0.55),
               (rgb(64, 138, 154), 0.74), (rgb(176, 220, 222), 0.9), (rgb(242, 248, 248), 1))!
        .draw(in: NSRect(x: 0, y: 0, width: w, height: h), angle: 90)

    lockup(w / 2, 46, 46)
    pill(w / 2, 196, "2026", "Real switches, on your Mac")
    let white = rgb(236, 240, 244)
    centred(attributed("Every keystroke,", 92, .medium, white, kern: -2), w / 2, 284)
    centred(attributed("mechanical", 92, .medium, white, kern: -2), w / 2, 386)
    centred(attributed("23 real keyboard switches and four tones, in every app, without logging a single key.",
                       29, .regular, rgb(255, 255, 255, 0.86)), w / 2, 522)

    // The app, running off the bottom edge into the fade.
    let app = NSRect(x: (w - 900) / 2, y: 650, width: 900, height: 900 * 656 / 640)
    NSGraphicsContext.saveGraphicsState()
    let shadow = NSShadow()
    shadow.shadowColor = NSColor.black.withAlphaComponent(0.45)
    shadow.shadowOffset = NSSize(width: 0, height: 24)
    shadow.shadowBlurRadius = 60
    shadow.set()
    rgb(30, 36, 50).setFill()
    NSBezierPath(roundedRect: app, xRadius: 24, yRadius: 24).fill()
    NSGraphicsContext.restoreGraphicsState()
    image("docs/media/app.jpg", app, radius: 24)

    NSGradient(colors: [rgb(242, 248, 248, 0), rgb(242, 248, 248, 1)])!
        .draw(in: NSRect(x: 0, y: h - 260, width: w, height: 260), angle: 90)
}

// The "New in 0.1.0" banner.
try render(1800, 620, "docs/media/release-0.1.png") { w, h in
    NSGradient(colors: [rgb(11, 16, 26), rgb(24, 64, 88)])!
        .draw(in: NSRect(x: 0, y: 0, width: w, height: h), angle: 25)
    glow(w - 380, 310, 760, rgb(77, 229, 222, 0.34))
    glow(w - 120, 560, 560, rgb(255, 150, 135, 0.3))
    glow(w - 620, 40, 460, rgb(250, 210, 100, 0.24))

    attributed("Clackski 0.1.0", 34, .semibold, rgb(77, 229, 222)).draw(at: NSPoint(x: 120, y: 150))
    attributed("The first release.", 92, .semibold, .white, kern: -2).draw(at: NSPoint(x: 116, y: 206))
    attributed("23 switches · 4 tones · a frosted-glass panel · signed and notarized",
               30, .regular, rgb(255, 255, 255, 0.72)).draw(at: NSPoint(x: 122, y: 352))
    image("assets/logopng.png", NSRect(x: w - 660, y: 30, width: 560, height: 560))
}
