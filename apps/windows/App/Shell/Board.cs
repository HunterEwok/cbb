// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Runtime.InteropServices;
using System.Runtime.InteropServices.WindowsRuntime;
using System.Text;
using Cbb.Engines;
using Windows.ApplicationModel.DataTransfer;
using Windows.Graphics.Imaging;
using Windows.Storage.Streams;

namespace Cbb.Shell;

/// <summary>
/// The clipboard for the engine inside the app. With a service its helper
/// does this (internal/pasteboard), with the same marks of a secret.
/// </summary>
internal sealed class Board : IBoard
{
    private const string Exclude = "ExcludeClipboardContentFromMonitorProcessing", Ignore = "Clipboard Viewer Ignore",
        InHistory = "CanIncludeInClipboardHistory", InCloud = "CanUploadToCloudClipboard", Png = "PNG", Gif = "GIF";

    private readonly Microsoft.UI.Dispatching.DispatcherQueue _queue = Microsoft.UI.Dispatching.DispatcherQueue.GetForCurrentThread();

    /// <summary>The number of the clipboard's last change that this app made.</summary>
    private uint _own;

    public event Action? Copied;

    public Board() => Clipboard.ContentChanged += (_, _) =>
    {
        if (Native.GetClipboardSequenceNumber() != Volatile.Read(ref _own))
        {
            Copied?.Invoke();
        }
    };

    public Task<BoardItem?> Read() => OnWindow(async () =>
    {
        var view = Clipboard.GetContent();
        bool secret = view.Contains(Exclude) || view.Contains(Ignore) || (view.Contains(InHistory) && await IsZero(view).ConfigureAwait(true));
        if (view.Contains(StandardDataFormats.StorageItems))
        {
            // Files go to one device, as the person says.
            return null;
        }
        if (view.Contains(StandardDataFormats.Text))
        {
            string text = (await view.GetTextAsync()).ReplaceLineEndings("\n");
            string html = !secret && view.Contains(StandardDataFormats.Html) ? HtmlFormatHelper.GetStaticFragment(await view.GetHtmlFormatAsync()) : "";
            return new BoardItem(text, html, Secret: secret);
        }
        foreach (var (format, type) in ((string, string)[])[(Gif, "image/gif"), (Png, "image/png")])
        {
            if (view.Contains(format) && await view.GetDataAsync(format) is IRandomAccessStream stream)
            {
                return new BoardItem("", Image: await Bytes(stream).ConfigureAwait(true), ImageType: type, Secret: secret);
            }
        }
        if (!view.Contains(StandardDataFormats.Bitmap))
        {
            return null;
        }
        using var bitmap = await (await view.GetBitmapAsync()).OpenReadAsync();
        return new BoardItem("", Image: await ToPng(bitmap).ConfigureAwait(true), ImageType: "image/png", Secret: secret);
    });

    public Task Write(BoardItem item) => OnWindow<object?>(async () =>
    {
        var package = new DataPackage { RequestedOperation = DataPackageOperation.Copy };
        if (item.Text.Length > 0)
        {
            package.SetText(item.Text.ReplaceLineEndings("\r\n"));
        }
        if (item.Html.Length > 0)
        {
            package.SetHtmlFormat(HtmlFormatHelper.CreateHtmlFormat(item.Html));
        }
        if (item.Image is { } image)
        {
            package.SetBitmap(RandomAccessStreamReference.CreateFromStream(await Stream(image).ConfigureAwait(true)));
            if (item.ImageType is "image/png" or "image/gif")
            {
                package.SetData(item.ImageType == "image/png" ? Png : Gif, await Stream(image).ConfigureAwait(true));
            }
        }
        if (item.Secret)
        {
            package.SetData(Exclude, await Stream([0]).ConfigureAwait(true));
            package.SetData(Ignore, await Stream([0]).ConfigureAwait(true));
            package.SetData(InHistory, await Stream(new byte[4]).ConfigureAwait(true));
            package.SetData(InCloud, await Stream(new byte[4]).ConfigureAwait(true));
        }
        Put(package);
        return null;
    });

    public Task ClearIfUnchanged() => OnWindow(() =>
    {
        if (Native.GetClipboardSequenceNumber() == Volatile.Read(ref _own))
        {
            Clipboard.Clear();
            Volatile.Write(ref _own, Native.GetClipboardSequenceNumber());
        }
        return Task.FromResult<object?>(null);
    });

    /// <summary>A text of the app itself, as the person pressed Copy; it goes to the group as any other copy.</summary>
    public static void CopyText(string text)
    {
        var package = new DataPackage();
        package.SetText(text);
        Clipboard.SetContent(package);
        // It stays when the app ends.
        Clipboard.Flush();
    }

    private void Put(DataPackage package)
    {
        Clipboard.SetContent(package);
        // Each other program gets the bytes now: none waits for this one.
        Clipboard.Flush();
        Volatile.Write(ref _own, Native.GetClipboardSequenceNumber());
    }

    private static async Task<bool> IsZero(DataPackageView view) =>
        await view.GetDataAsync(InHistory) is IRandomAccessStream stream && (await Bytes(stream).ConfigureAwait(true)).All(b => b == 0);

    private static async Task<byte[]> Bytes(IRandomAccessStream stream)
    {
        using var input = stream.AsStreamForRead();
        using var all = new MemoryStream();
        await input.CopyToAsync(all).ConfigureAwait(true);
        return all.ToArray();
    }

    private static async Task<IRandomAccessStream> Stream(byte[] bytes)
    {
        var stream = new InMemoryRandomAccessStream();
        await stream.WriteAsync(bytes.AsBuffer());
        stream.Seek(0);
        return stream;
    }

    private static async Task<byte[]> ToPng(IRandomAccessStream bitmap)
    {
        var decoder = await BitmapDecoder.CreateAsync(bitmap);
        using var picture = await decoder.GetSoftwareBitmapAsync(BitmapPixelFormat.Bgra8, BitmapAlphaMode.Straight);
        using var output = new InMemoryRandomAccessStream();
        var encoder = await BitmapEncoder.CreateAsync(BitmapEncoder.PngEncoderId, output);
        encoder.SetSoftwareBitmap(picture);
        await encoder.FlushAsync();
        output.Seek(0);
        return await Bytes(output).ConfigureAwait(true);
    }

    /// <summary>The clipboard belongs to the thread of the windows. Another program may hold it for a moment.</summary>
    private Task<T> OnWindow<T>(Func<Task<T>> work)
    {
        var done = new TaskCompletionSource<T>(TaskCreationOptions.RunContinuationsAsynchronously);
        bool asked = _queue.TryEnqueue(async () =>
        {
            const int held = unchecked((int)0x800401D0);
            for (int left = 10; ; left--)
            {
                try
                {
                    done.SetResult(await work().ConfigureAwait(true));
                    return;
                }
                catch (COMException e) when (e.HResult == held && left > 0)
                {
                    await Task.Delay(50).ConfigureAwait(true);
                }
                catch (Exception e)
                {
                    done.SetException(e);
                    return;
                }
            }
        });
        if (!asked)
        {
            done.SetCanceled();
        }
        return done.Task;
    }
}
