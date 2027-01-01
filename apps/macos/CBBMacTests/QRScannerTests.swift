// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import AVFoundation
import XCTest
@testable import CBB

/// The scanner with a camera of the test's own: the Mac's stays off.
final class QRScannerTests: XCTestCase {
    /// The session draws into the layer until it has stopped. Closing the
    /// screen lets go of everything at once, and a layer freed before the
    /// session stopped ended the app in CAImageQueueInvalidate.
    @MainActor func testTheLayerOutlivesTheSession() {
        let camera = TestCamera(stopping: expectation(description: "the camera stops"), gone: expectation(description: "the layer goes"))
        autoreleasepool {
            let view = NSView()
            view.wantsLayer = true
            let reader = QRReader(camera: camera, found: { _ in }, refused: {})
            reader.start(in: view)
            XCTAssertNotNil(camera.layer?.superlayer)
            camera.answer?(true)
            reader.stop()
        }
        wait(for: [camera.stopping], timeout: 10)
        // What was drawn in this turn holds its layers until it is flushed.
        CATransaction.flush()
        XCTAssertEqual(camera.started, 1)
        XCTAssertNotNil(camera.layer, "the layer is gone while the camera still draws into it")
        camera.stops.signal()
        wait(for: [camera.gone], timeout: 10)
        XCTAssertEqual(camera.goneOnMain, true)
    }

    /// The person closes the screen with the system's question still open, and
    /// answers it then: nothing would stop a camera that starts now.
    @MainActor func testALateYesStartsNoCamera() {
        let camera = TestCamera(stopping: expectation(description: "the camera stops"), gone: nil)
        camera.stops.signal()
        let reader = QRReader(camera: camera, found: { _ in }, refused: { XCTFail("the person said yes") })
        reader.start(in: NSView())
        reader.stop()
        wait(for: [camera.stopping], timeout: 10)
        camera.answer?(true)
        reader.queue.sync {}
        XCTAssertEqual(camera.started, 0)
    }

    @MainActor func testANoIsSaid() {
        let camera = TestCamera(stopping: nil, gone: nil)
        let refused = expectation(description: "refused")
        let reader = QRReader(camera: camera, found: { _ in }, refused: { refused.fulfill() })
        reader.start(in: NSView())
        withExtendedLifetime(reader) { camera.answer?(false) }
        wait(for: [refused], timeout: 10)
        XCTAssertEqual(camera.started, 0)
    }
}

/// A camera that stops only when the test lets it, and tells when its layer
/// is freed.
private final class TestCamera: QRCamera, @unchecked Sendable {
    final class Layer: CALayer {
        var freed: (() -> Void)?
        deinit { freed?() }
    }

    private(set) weak var layer: Layer?
    private(set) var answer: (@Sendable (Bool) -> Void)?
    private(set) var started = 0
    private(set) var goneOnMain: Bool?
    let stopping: XCTestExpectation!
    let gone: XCTestExpectation!
    let stops = DispatchSemaphore(value: 0)

    init(stopping: XCTestExpectation?, gone: XCTestExpectation?) {
        self.stopping = stopping
        self.gone = gone
    }

    @MainActor func picture() -> CALayer {
        let made = Layer()
        made.freed = { [weak self] in
            self?.goneOnMain = Thread.isMainThread
            self?.gone?.fulfill()
        }
        layer = made
        return made
    }

    func ask(_ answer: @escaping @Sendable (Bool) -> Void) { self.answer = answer }

    func start(_ frames: AVCaptureVideoDataOutputSampleBufferDelegate, on queue: DispatchQueue) { started += 1 }

    func stop() {
        stopping?.fulfill()
        _ = stops.wait(timeout: .now() + 10)
    }
}
