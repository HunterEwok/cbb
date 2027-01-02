// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Runtime.InteropServices;

namespace Cbb.Shell;

/// <summary>
/// The YubiKey in this computer, by the smart card service of Windows. Its
/// state, as the PIN that the person gave, lives as long as the connection,
/// so that stays open between the calls of one piece of work.
/// </summary>
internal sealed partial class Card(Action<string> log) : IDisposable
{
    private static readonly TimeSpan s_idle = TimeSpan.FromSeconds(30);
    private readonly Lock _lock = new();
    private nint _context, _card;
    private int _protocol;
    private Timer? _idle;

    /// <summary>The answer of the card; null when there is none, or it left.</summary>
    public unsafe byte[]? Transmit(ReadOnlySpan<byte> apdu)
    {
        lock (_lock)
        {
            if (_card == 0 && !Connect())
            {
                return null;
            }
            byte[] answer = new byte[65538];
            uint length = (uint)answer.Length;
            int failed;
            var head = new IoRequest { Protocol = _protocol, Length = (uint)sizeof(IoRequest) };
            fixed (byte* input = apdu, output = answer)
            {
                failed = SCardTransmit(_card, &head, input, (uint)apdu.Length, null, output, ref length);
            }
            if (failed != 0)
            {
                log($"the YubiKey: SCardTransmit: 0x{failed:x8}");
                Disconnect();
                return null;
            }
            _idle ??= new Timer(_ => Dispose());
            _idle.Change(s_idle, Timeout.InfiniteTimeSpan);
            return answer[..(int)length];
        }
    }

    private unsafe bool Connect()
    {
        int failed = SCardEstablishContext(0, 0, 0, out _context);
        uint length = 0;
        if (failed == 0)
        {
            failed = SCardListReaders(_context, null, null, ref length);
        }
        char[] names = new char[length];
        if (failed == 0)
        {
            fixed (char* p = names)
            {
                failed = SCardListReaders(_context, null, p, ref length);
            }
        }
        string? reader = failed != 0 ? null : new string(names).Split('\0', StringSplitOptions.RemoveEmptyEntries)
            .FirstOrDefault(n => n.Contains("yubi", StringComparison.OrdinalIgnoreCase));
        if (reader is not null)
        {
            const int shared = 2, any = 3;
            failed = SCardConnect(_context, reader, shared, any, out _card, out _protocol);
        }
        if (_card != 0)
        {
            return true;
        }
        log(reader is null && failed == 0 ? "the YubiKey: none is plugged in" : $"the YubiKey: 0x{failed:x8}");
        Disconnect();
        return false;
    }

    private void Disconnect()
    {
        if (_card != 0)
        {
            // Reset: the PIN is asked again next time.
            _ = SCardDisconnect(_card, 1);
        }
        if (_context != 0)
        {
            _ = SCardReleaseContext(_context);
        }
        (_card, _context) = (0, 0);
    }

    public void Dispose()
    {
        lock (_lock)
        {
            Disconnect();
        }
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct IoRequest
    {
        public int Protocol;
        public uint Length;
    }

    [LibraryImport("winscard.dll")]
    [DefaultDllImportSearchPaths(DllImportSearchPath.System32)]
    private static partial int SCardEstablishContext(uint scope, nint reserved1, nint reserved2, out nint context);

    [LibraryImport("winscard.dll", EntryPoint = "SCardListReadersW", StringMarshalling = StringMarshalling.Utf16)]
    [DefaultDllImportSearchPaths(DllImportSearchPath.System32)]
    private static unsafe partial int SCardListReaders(nint context, string? groups, char* readers, ref uint length);

    [LibraryImport("winscard.dll", EntryPoint = "SCardConnectW", StringMarshalling = StringMarshalling.Utf16)]
    [DefaultDllImportSearchPaths(DllImportSearchPath.System32)]
    private static partial int SCardConnect(nint context, string reader, int share, int protocols, out nint card, out int protocol);

    [LibraryImport("winscard.dll")]
    [DefaultDllImportSearchPaths(DllImportSearchPath.System32)]
    private static unsafe partial int SCardTransmit(nint card, IoRequest* send, byte* input, uint length, IoRequest* receive, byte* output, ref uint outputLength);

    [LibraryImport("winscard.dll")]
    [DefaultDllImportSearchPaths(DllImportSearchPath.System32)]
    private static partial int SCardDisconnect(nint card, int disposition);

    [LibraryImport("winscard.dll")]
    [DefaultDllImportSearchPaths(DllImportSearchPath.System32)]
    private static partial int SCardReleaseContext(nint context);
}
