// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Runtime.InteropServices.WindowsRuntime;
using Cbb.Engines;
using Microsoft.UI.Dispatching;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Windows.Graphics.Imaging;
using Windows.Media.Capture;
using Windows.Media.Capture.Frames;
using Windows.Media.Core;

namespace Cbb.Shell;

/// <summary>The picture of the camera, which says each text that a QR code in it has.</summary>
internal sealed class Scanner : IAsyncDisposable
{
    private readonly Action<string> _reads;
    private readonly Action<string> _log;
    private readonly MediaPlayerElement _view = new() { Stretch = Stretch.UniformToFill, AreTransportControlsEnabled = false, AutoPlay = true };
    private readonly DispatcherQueue _queue = DispatcherQueue.GetForCurrentThread();
    private MediaCapture? _camera;
    private MediaFrameReader? _frames;
    private byte[] _gray = [];
    private int _busy;
    private bool _gone;

    private Scanner(Action<string> reads, Action<string> log) => (_reads, _log) = (reads, log);

    /// <summary>A view that runs the camera as long as it shows.</summary>
    public static Func<Action<string>, FrameworkElement> View(Action<Exception> fails, Action<string> log) => reads =>
    {
        var room = new Grid();
        Scanner? scanner = null;
        room.Loaded += async (_, _) =>
        {
            scanner = new Scanner(reads, log);
            room.Children.Add(scanner._view);
            try
            {
                await scanner.Start().ConfigureAwait(true);
            }
            catch (Exception e)
            {
                room.Children.Clear();
                fails(e);
            }
        };
        room.Unloaded += async (_, _) =>
        {
            room.Children.Clear();
            if (scanner is { } last)
            {
                scanner = null;
                await last.DisposeAsync().ConfigureAwait(true);
            }
        };
        return room;
    };

    private async Task Start()
    {
        _camera = new MediaCapture();
        await _camera.InitializeAsync(new MediaCaptureInitializationSettings
        {
            StreamingCaptureMode = StreamingCaptureMode.Video, MemoryPreference = MediaCaptureMemoryPreference.Cpu,
            SharingMode = MediaCaptureSharingMode.ExclusiveControl,
        });
        var source = Colour(MediaStreamType.VideoPreview) ?? Colour(MediaStreamType.VideoRecord)
            ?? throw new NotSupportedException("the camera has no picture in colour");
        if (_gone)
        {
            await DisposeAsync().ConfigureAwait(true);
            return;
        }
        _view.Source = MediaSource.CreateFromMediaFrameSource(source);
        _frames = await _camera.CreateFrameReaderAsync(source, Windows.Media.MediaProperties.MediaEncodingSubtypes.Bgra8);
        _frames.AcquisitionMode = MediaFrameReaderAcquisitionMode.Realtime;
        _frames.FrameArrived += Came;
        if (await _frames.StartAsync() is var said && said != MediaFrameReaderStartStatus.Success)
        {
            throw new InvalidOperationException("the camera gives no pictures: " + said);
        }
    }

    private MediaFrameSource? Colour(MediaStreamType stream) => _camera!.FrameSources.Values
        .FirstOrDefault(s => s.Info.SourceKind == MediaFrameSourceKind.Color && s.Info.MediaStreamType == stream);

    public async ValueTask DisposeAsync()
    {
        _gone = true;
        _view.Source = null;
        if (_frames is { } frames)
        {
            _frames = null;
            frames.FrameArrived -= Came;
            await frames.StopAsync();
            frames.Dispose();
        }
        _camera?.Dispose();
        _camera = null;
    }

    /// <summary>A picture came, on a thread of the system. While one is read the others go by.</summary>
    private void Came(MediaFrameReader sender, MediaFrameArrivedEventArgs args)
    {
        if (Interlocked.Exchange(ref _busy, 1) != 0)
        {
            return;
        }
        try
        {
            using var frame = sender.TryAcquireLatestFrame();
            if (frame?.VideoMediaFrame?.SoftwareBitmap is not { } bitmap)
            {
                return;
            }
            using var gray = SoftwareBitmap.Convert(bitmap, BitmapPixelFormat.Gray8);
            (int width, int height) = (gray.PixelWidth, gray.PixelHeight);
            if (_gray.Length != width * height)
            {
                _gray = new byte[width * height];
            }
            gray.CopyToBuffer(_gray.AsBuffer());
            foreach (string text in Qr.Read(_gray, width, height, width))
            {
                _queue.TryEnqueue(() =>
                {
                    if (!_gone)
                    {
                        _reads(text);
                    }
                });
            }
        }
        catch (Exception e) when (e is ObjectDisposedException or InvalidOperationException or System.Runtime.InteropServices.COMException)
        {
            // The camera went while its last picture was read.
            _log("a picture of the camera was not read: " + e);
        }
        finally
        {
            Volatile.Write(ref _busy, 0);
        }
    }
}
