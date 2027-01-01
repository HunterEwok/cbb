// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import AVFoundation
import SwiftUI
import Vision

/// The Mac's camera reading QR codes, for the rare Mac with one (docs/scenario.md,
/// "Capabilities"): computers join and add devices without a camera by
/// default, and "Scan QR Code" shows only where a camera exists. Vision
/// finds the code in the camera's frames; found gets each code's text. When
/// the person says no to the first question, a struck-out camera takes the
/// place of the picture.
struct QRScanner: View {
    @Environment(\.usesCamera) private var uses
    @State private var refused = false

    let found: @MainActor (String) -> Void

    /// Whether this Mac has a camera, a built-in one or one plugged in, that
    /// the app may use or may still ask for.
    static var available: Bool {
        let access = AVCaptureDevice.authorizationStatus(for: .video)
        guard access != .denied, access != .restricted else { return false }
        return !AVCaptureDevice.DiscoverySession(deviceTypes: [.builtInWideAngleCamera, .external],
                                                 mediaType: .video, position: .unspecified).devices.isEmpty
    }

    var body: some View {
        if refused || !uses {
            NoCamera()
        } else {
            CameraPicture(found: found) { refused = true }
        }
    }
}

/// The camera's picture, and the codes in it.
private struct CameraPicture: NSViewRepresentable {
    let found: @MainActor (String) -> Void
    /// The person did not allow the camera.
    let refused: @MainActor () -> Void

    func makeNSView(context: Context) -> NSView {
        let view = NSView()
        view.wantsLayer = true
        context.coordinator.start(in: view)
        return view
    }

    func updateNSView(_ view: NSView, context: Context) {
        context.coordinator.preview?.frame = view.bounds
    }

    static func dismantleNSView(_ view: NSView, coordinator: QRReader) {
        coordinator.stop()
    }

    func makeCoordinator() -> QRReader { QRReader(camera: MacCamera(), found: found, refused: refused) }
}

/// The camera as the reader uses it; the tests have one of their own.
protocol QRCamera: Sendable {
    /// The layer that shows the picture.
    @MainActor func picture() -> CALayer
    /// Whether the person allows the camera; the first time the system asks.
    func ask(_ answer: @escaping @Sendable (Bool) -> Void)
    /// Turns the camera on; its frames come on the queue.
    func start(_ frames: AVCaptureVideoDataOutputSampleBufferDelegate, on queue: DispatchQueue)
    /// Turns the camera off and returns when nothing draws any more.
    func stop()
}

/// The Mac's own camera.
final class MacCamera: QRCamera, @unchecked Sendable {
    private let session = AVCaptureSession()

    @MainActor func picture() -> CALayer {
        let layer = AVCaptureVideoPreviewLayer(session: session)
        layer.videoGravity = .resizeAspectFill
        return layer
    }

    func ask(_ answer: @escaping @Sendable (Bool) -> Void) {
        AVCaptureDevice.requestAccess(for: .video, completionHandler: answer)
    }

    func start(_ frames: AVCaptureVideoDataOutputSampleBufferDelegate, on queue: DispatchQueue) {
        guard let device = AVCaptureDevice.default(for: .video),
              let input = try? AVCaptureDeviceInput(device: device), session.canAddInput(input) else { return }
        session.beginConfiguration()
        session.addInput(input)
        let output = AVCaptureVideoDataOutput()
        output.alwaysDiscardsLateVideoFrames = true
        output.setSampleBufferDelegate(frames, queue: queue)
        if session.canAddOutput(output) { session.addOutput(output) }
        session.commitConfiguration()
        session.startRunning()
    }

    func stop() { session.stopRunning() }
}

/// Shows the camera in a view and reads the codes in its frames.
final class QRReader: NSObject, AVCaptureVideoDataOutputSampleBufferDelegate, @unchecked Sendable {
    private let camera: any QRCamera
    private let found: @MainActor (String) -> Void
    private let refused: @MainActor () -> Void
    let queue = DispatchQueue(label: "cbb.qr")
    private(set) var preview: CALayer?
    /// Every fifth frame is read: enough for a code held up, light on the CPU.
    private var frame = 0
    /// The picture is gone. Read and written on the queue: the person's
    /// yes to the camera may come after it.
    private var stopped = false

    init(camera: any QRCamera, found: @escaping @MainActor (String) -> Void, refused: @escaping @MainActor () -> Void) {
        self.camera = camera
        self.found = found
        self.refused = refused
    }

    /// Asks for the camera the first time (NSCameraUsageDescription),
    /// then shows it in view.
    @MainActor func start(in view: NSView) {
        let layer = camera.picture()
        layer.frame = view.bounds
        view.layer?.addSublayer(layer)
        preview = layer
        camera.ask { [weak self] granted in
            guard let self else { return }
            guard granted else {
                let refused = self.refused
                Task { @MainActor in refused() }
                return
            }
            self.queue.async {
                if !self.stopped { self.camera.start(self, on: self.queue) }
            }
        }
    }

    /// The session draws into the layer until it stops, which takes a
    /// moment on the queue: the layer is kept until then, and let go on
    /// the main thread, where views live.
    func stop() {
        queue.async {
            self.stopped = true
            self.camera.stop()
            DispatchQueue.main.async { self.preview = nil }
        }
    }

    func captureOutput(_ output: AVCaptureOutput, didOutput sample: CMSampleBuffer, from connection: AVCaptureConnection) {
        frame += 1
        guard frame % 5 == 0, let pixels = CMSampleBufferGetImageBuffer(sample) else { return }
        let request = VNDetectBarcodesRequest()
        request.symbologies = [.qr]
        try? VNImageRequestHandler(cvPixelBuffer: pixels).perform([request])
        for text in (request.results ?? []).compactMap(\.payloadStringValue) {
            let found = found
            Task { @MainActor in found(text) }
        }
    }
}
