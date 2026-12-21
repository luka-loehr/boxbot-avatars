// render-check.swift: proves the engine runs natively in Swift.
//
// Renders every state through CoreGraphics into one PNG. Build and run:
//   cargo build --release --manifest-path ../engine/Cargo.toml
//   swiftc -parse-as-library BoxBot.swift render-check.swift -import-objc-header ../engine/include/boxbot.h \
//     -L ../engine/target/release -lboxbot -o /tmp/boxbot-render-check
//   /tmp/boxbot-render-check out.png

import CoreGraphics
import Foundation
import ImageIO
import UniformTypeIdentifiers

@main
enum RenderCheck {
    static func main() {
        let out = CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "boxbot-swift.png"
        let states = BoxBot.states.filter { $0 != "waking" }
        let cell = 240
        let cols = 5
        let rows = (states.count + cols - 1) / cols
        let ctx = CGContext(
            data: nil, width: cell * cols, height: cell * rows, bitsPerComponent: 8, bytesPerRow: 0,
            space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
        ctx.setFillColor(CGColor(srgbRed: 0.96, green: 0.95, blue: 0.94, alpha: 1))
        ctx.fill(CGRect(x: 0, y: 0, width: cell * cols, height: cell * rows))
        // CoreGraphics starts at the bottom left; the engine draws from the top left
        ctx.translateBy(x: 0, y: CGFloat(cell * rows))
        ctx.scaleBy(x: 1, y: -1)

        for (n, name) in states.enumerated() {
            let bot = BoxBot(seed: 7, state: "idle", rgb: BoxBot.colors[n % BoxBot.colors.count].rgb)
            if n >= cols { // the second row checks the style: rounder hat, no shadow line, bigger eyes
                bot.setStyle("hat_round", 1.0)
                bot.setStyle("hat_foot", 0.5)
                bot.setStyle("shadow", 0)
                bot.setStyle("eyes", 1.2)
            }
            for _ in 0..<90 { bot.step(1.0 / 60.0) }
            bot.setState(name, immediate: true)
            for _ in 0..<(name == "done" ? 25 : 100) { bot.step(1.0 / 60.0) }
            ctx.saveGState()
            ctx.translateBy(x: CGFloat((n % cols) * cell), y: CGFloat((n / cols) * cell))
            bot.draw(in: ctx, size: CGFloat(cell))
            ctx.restoreGState()
        }

        let url = URL(fileURLWithPath: out)
        let dest = CGImageDestinationCreateWithURL(url as CFURL, UTType.png.identifier as CFString, 1, nil)!
        CGImageDestinationAddImage(dest, ctx.makeImage()!, nil)
        guard CGImageDestinationFinalize(dest) else { fatalError("could not write \(out)") }
        print("wrote \(out): \(states.joined(separator: ", "))")
    }
}
