// The control for SPK-02: a bare Swift and Metal window that only clears its picture, no video, no text, no Rust.
// What it misses is macOS's doing. swiftc -O control.swift -o control && ./control SECONDS
import AppKit
import Metal
import QuartzCore

final class Control: NSObject, NSApplicationDelegate, CAMetalDisplayLinkDelegate {
    let seconds = Double(CommandLine.arguments.dropFirst().first ?? "60") ?? 60
    let device = MTLCreateSystemDefaultDevice()!
    lazy var queue = device.makeCommandQueue()!
    var window: NSWindow!
    var link: CAMetalDisplayLink!
    var start = 0.0, drawn = 0
    let lock = NSLock()
    var shown: [Double] = []

    func applicationDidFinishLaunching(_: Notification) {
        window = NSWindow(contentRect: NSRect(x: 40, y: 300, width: 960, height: 540), styleMask: [.titled], backing: .buffered, defer: false)
        window.title = "SPK-02 control"
        window.level = .floating
        let layer = CAMetalLayer()
        layer.device = device
        layer.pixelFormat = .bgra8Unorm
        layer.drawableSize = CGSize(width: 1920, height: 1080)
        layer.contentsScale = 2
        window.contentView!.layer = layer
        window.contentView!.wantsLayer = true
        window.orderFrontRegardless()
        Thread.detachNewThread {
            Thread.current.qualityOfService = .userInteractive
            self.link = CAMetalDisplayLink(metalLayer: layer)
            self.link.delegate = self
            self.link.preferredFrameLatency = 1
            self.link.preferredFrameRateRange = CAFrameRateRange(minimum: 60, maximum: 60, preferred: 60)
            self.link.add(to: .current, forMode: .default)
            RunLoop.current.run()
        }
    }

    func metalDisplayLink(_: CAMetalDisplayLink, needsUpdate update: CAMetalDisplayLink.Update) {
        let now = CACurrentMediaTime()
        if start == 0 { start = now }
        if now - start > seconds { finish() }
        let pass = MTLRenderPassDescriptor()
        pass.colorAttachments[0].texture = update.drawable.texture
        pass.colorAttachments[0].loadAction = .clear
        pass.colorAttachments[0].clearColor = MTLClearColor(red: 0, green: 0, blue: drawn % 2 == 0 ? 0.3 : 0.31, alpha: 1)
        let buffer = queue.makeCommandBuffer()!
        buffer.makeRenderCommandEncoder(descriptor: pass)!.endEncoding()
        if now - start > 1 { // as in the trial: the first second is left out
            drawn += 1
            update.drawable.addPresentedHandler { d in self.lock.withLock { self.shown.append(d.presentedTime) } }
        }
        buffer.present(update.drawable)
        buffer.commit()
    }

    func finish() -> Never {
        Thread.sleep(forTimeInterval: 0.2)
        let real = lock.withLock { shown.filter { $0 > 0 }.sorted() }
        let gaps = zip(real, real.dropFirst()).filter { $1 - $0 > 0.025 }.count
        print("control: \(drawn) drawn, \(drawn - real.count) never shown, \(gaps) times a picture stayed a refresh or more too long")
        exit(0)
    }
}

let app = NSApplication.shared
let control = Control()
app.delegate = control
app.setActivationPolicy(.accessory)
app.run()
