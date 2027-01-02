// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Buffers.Binary;
using Google.Protobuf;

namespace Cbb.Engines;

/// <summary>The service's frames: a big-endian length of four bytes, then the message (docs/api.md, "The engine in the service").</summary>
public static class Frames
{
    /// <summary>The longest message.</summary>
    public const int Most = (1 << 20) + (64 << 10);

    public static byte[] Write(IMessage message)
    {
        int size = message.CalculateSize();
        if (size > Most)
        {
            throw new ServiceAway(ServiceAway.Reason.Broken, $"a message of {size} bytes is longer than a frame takes");
        }
        var frame = new byte[4 + size];
        BinaryPrimitives.WriteInt32BigEndian(frame, size);
        message.WriteTo(frame.AsSpan(4));
        return frame;
    }

    /// <summary>The next message; null when the other end closed the connection between two.</summary>
    public static async Task<byte[]?> Read(Stream from, CancellationToken stop)
    {
        var head = new byte[4];
        int got = await from.ReadAtLeastAsync(head, 4, throwOnEndOfStream: false, stop).ConfigureAwait(false);
        if (got == 0)
        {
            return null;
        }
        uint size = got == 4 ? BinaryPrimitives.ReadUInt32BigEndian(head) : uint.MaxValue;
        if (size > Most)
        {
            throw new ServiceAway(ServiceAway.Reason.Broken, got == 4 ? $"a frame of {size} bytes" : "the connection ended within a frame");
        }
        var body = new byte[size];
        await from.ReadExactlyAsync(body, stop).ConfigureAwait(false);
        return body;
    }
}
