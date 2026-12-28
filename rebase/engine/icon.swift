// The project's icon in the shape macOS wants: docs/icon.png inside a margin, with rounder corners. Started by app.sh: icon.swift FROM.png TO.iconset
import AppKit
let from = NSImage(contentsOfFile: CommandLine.arguments[1])!, to = CommandLine.arguments[2]
for (points, times) in [16, 32, 128, 256, 512].flatMap({ [($0, 1), ($0, 2)] }) {
    let n = points * times, side = CGFloat(n), edge = side * 100 / 1024
    let bits = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: n, pixelsHigh: n, bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
    NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: bits); NSGraphicsContext.current!.imageInterpolation = .high
    let box = NSRect(x: edge, y: edge, width: side - 2 * edge, height: side - 2 * edge)
    NSBezierPath(roundedRect: box, xRadius: box.width * 0.2237, yRadius: box.width * 0.2237).addClip()
    from.draw(in: box, from: .zero, operation: .copy, fraction: 1)
    try! bits.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: "\(to)/icon_\(points)x\(points)\(times == 2 ? "@2x" : "").png"))
}
