// BoxBot.swift: the Apple face of the boxbot engine.
//
// All motion lives in the Rust engine (../engine, linked as libboxbot.a with
// include/boxbot.h). This file only feeds it time and input and replays the
// display list it returns with CoreGraphics. It works the same on iOS and
// macOS, in UIKit, AppKit or a SwiftUI Canvas.

import CoreGraphics
import Foundation

public final class BoxBot {
    public static let states: [String] = (0..<boxbot_state_count()).map { String(cString: boxbot_state_name($0)) }
    public static let gestures: [String] = (0..<boxbot_gesture_count()).map { String(cString: boxbot_gesture_name($0)) }
    public static let shapes: [String] = (0..<boxbot_shape_count()).map { String(cString: boxbot_shape_name($0)) }
    /// Every adjustable part of the look, with its range. A shape is a preset of all of them.
    public static let style: [(name: String, min: Float, max: Float)] = (0..<boxbot_style_count()).map {
        (String(cString: boxbot_style_name($0)), boxbot_style_min($0), boxbot_style_max($0))
    }
    public static let colors: [(name: String, rgb: UInt32)] = (0..<boxbot_color_count()).map {
        (String(cString: boxbot_color_name($0)), boxbot_color_rgb($0))
    }

    private let bot: OpaquePointer

    /// FNV-1a over the UTF-8 bytes of an id: the same seed on every platform.
    public static func seed(_ id: String) -> UInt32 {
        id.utf8.reduce(UInt32(2_166_136_261)) { ($0 ^ UInt32($1)) &* 16_777_619 }
    }

    /// A bot with the colour and shape that belong to its id.
    public init(id: String, state: String = "idle") {
        let seed = BoxBot.seed(id)
        bot = boxbot_new(seed, UInt32(BoxBot.states.firstIndex(of: state) ?? 2))
        boxbot_use_identity(bot, seed)
    }

    /// A bot with an explicit look. Orange and a cube by default.
    public init(seed: UInt32 = 1, state: String = "idle", rgb: UInt32 = 0xf2541b, shape: String = "cube") {
        bot = boxbot_new(seed, UInt32(BoxBot.states.firstIndex(of: state) ?? 2))
        boxbot_set_color(bot, rgb)
        boxbot_set_shape(bot, UInt32(BoxBot.shapes.firstIndex(of: shape) ?? 0))
    }

    deinit { boxbot_free(bot) }

    public var state: String { BoxBot.states[Int(boxbot_state(bot))] }
    public var target: String { BoxBot.states[Int(boxbot_target(bot))] }

    public func setState(_ name: String, immediate: Bool = false) {
        guard let i = BoxBot.states.firstIndex(of: name) else { return }
        boxbot_set_state(bot, UInt32(i), immediate ? 1 : 0)
    }

    public func play(_ gesture: String) {
        guard let i = BoxBot.gestures.firstIndex(of: gesture) else { return }
        boxbot_play(bot, UInt32(i))
    }

    public func setColor(_ rgb: UInt32) { boxbot_set_color(bot, rgb) }
    public func setShape(_ name: String) {
        if let i = BoxBot.shapes.firstIndex(of: name) { boxbot_set_shape(bot, UInt32(i)) }
    }
    public func setCompact(_ on: Bool) { boxbot_set_compact(bot, on ? 1 : 0) }
    /// Reduced motion is the default: gentle loops, small hops, no fidgeting. Pass false for the full performance.
    public func setReducedMotion(_ on: Bool) { boxbot_set_reduced_motion(bot, on ? 1 : 0) }
    /// Rosy cheeks. Off by default.
    public func setBlush(_ on: Bool) { boxbot_set_blush(bot, on ? 1 : 0) }
    /// A tongue, inside the open mouth and poking out while it works. Off by default.
    public func setTongue(_ on: Bool) { boxbot_set_tongue(bot, on ? 1 : 0) }
    /// The level hat, on by default: the hat stays parallel to the ground while the box tilts. Pass false and it turns with the box.
    public func setLevelHat(_ on: Bool) { boxbot_set_level_hat(bot, on ? 1 : 0) }
    /// Adjust one part of the look by name ("hat_round", "eyes", "shadow", ... see `BoxBot.style`).
    /// `setShape` loads that shape's preset of the whole style; call this after it.
    public func setStyle(_ name: String, _ value: Float) {
        if let i = BoxBot.style.firstIndex(where: { $0.name == name }) { boxbot_set_style(bot, UInt32(i), value) }
    }
    public func style(_ name: String) -> Float? {
        BoxBot.style.firstIndex(where: { $0.name == name }).map { boxbot_style(bot, UInt32($0)) }
    }

    /// Positions are relative to the face, in avatar widths.
    public func setPointer(dx: CGFloat, dy: CGFloat, active: Bool) { boxbot_set_pointer(bot, Float(dx), Float(dy), active ? 1 : 0) }
    public func setLook(dx: CGFloat, dy: CGFloat, active: Bool) { boxbot_set_look(bot, Float(dx), Float(dy), active ? 1 : 0) }
    public func setMouth(_ level: CGFloat) { boxbot_set_mouth(bot, Float(level)) }
    public func pet(distance: CGFloat) { boxbot_pet(bot, Float(distance)) }
    /// A point of the frame, 0..1 from the top left.
    public func poke(x: CGFloat, y: CGFloat) { boxbot_poke(bot, Float(x), Float(y)) }

    public func step(_ dt: TimeInterval) { boxbot_step(bot, Float(dt)) }

    /// Synchronize this avatar to a server's authoritative clock and state timestamp (ms).
    public func sync(serverMs: Double, state: String, stateSinceMs: Double) {
        let idx = UInt32(BoxBot.states.firstIndex(of: state) ?? 2)
        boxbot_sync(bot, serverMs, idx, stateSinceMs)
    }

    /// The display list of the current frame, for a renderer of your own (the commands are in ../docs/boxbot.md).
    public var displayList: [Float] {
        guard let base = boxbot_draw(bot) else { return [] }
        return Array(UnsafeBufferPointer(start: base, count: Int(boxbot_draw_len(bot))))
    }

    /// Draw the avatar into a square of `size` points whose origin is the top left.
    public func draw(in ctx: CGContext, size: CGFloat) {
        guard let base = boxbot_draw(bot) else { return }
        let f = UnsafeBufferPointer(start: base, count: Int(boxbot_draw_len(bot)))
        func p(_ i: Int) -> CGPoint { CGPoint(x: CGFloat(f[i]) * size, y: CGFloat(f[i + 1]) * size) }
        func color(_ i: Int) -> CGColor {
            CGColor(srgbRed: CGFloat(f[i]), green: CGFloat(f[i + 1]), blue: CGFloat(f[i + 2]), alpha: CGFloat(f[i + 3]))
        }
        ctx.saveGState()
        ctx.setLineJoin(.round)
        ctx.setLineCap(.round)
        var path = CGMutablePath()
        var i = 0
        replay: while i < f.count {
            let op = Int(f[i])
            i += 1
            switch op {
            case 1: path = CGMutablePath()
            case 2: path.move(to: p(i)); i += 2
            case 3: path.addLine(to: p(i)); i += 2
            case 4: path.addQuadCurve(to: p(i + 2), control: p(i)); i += 4
            case 5: path.addCurve(to: p(i + 4), control1: p(i), control2: p(i + 2)); i += 6
            case 6: path.closeSubpath()
            case 7:
                ctx.addPath(path)
                ctx.setFillColor(color(i))
                ctx.fillPath()
                i += 4
            case 8:
                ctx.addPath(path)
                ctx.setStrokeColor(color(i))
                ctx.setLineWidth(CGFloat(f[i + 4]) * size)
                ctx.strokePath()
                i += 5
            case 9: ctx.saveGState()
            case 10: ctx.restoreGState()
            case 11:
                ctx.addPath(path)
                ctx.clip()
            default: break replay // an unknown command: stop, but leave the context as it was
            }
        }
        ctx.restoreGState()
    }
}
