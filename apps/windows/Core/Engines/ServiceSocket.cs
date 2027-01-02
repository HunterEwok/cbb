// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Net.Sockets;

namespace Cbb.Engines;

/// <summary>The service's control socket. The engine's frames and the JSON requests both go there, each on a connection of its own.</summary>
public sealed class ServiceSocket(string path)
{
    public string Path { get; } = path;

    /// <summary>Where the service on this computer listens (docs/protocol.md, section 8).</summary>
    public static string Default()
    {
        string? set = Environment.GetEnvironmentVariable("CBB_SOCKET");
        return !string.IsNullOrEmpty(set)
            ? set
            : System.IO.Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.CommonApplicationData), "cbb", "run", "control.sock");
    }

    public async Task<Stream> Connect(CancellationToken stop)
    {
        var socket = new Socket(AddressFamily.Unix, SocketType.Stream, ProtocolType.Unspecified);
        try
        {
            await socket.ConnectAsync(new UnixDomainSocketEndPoint(Path), stop).ConfigureAwait(false);
            return new NetworkStream(socket, ownsSocket: true);
        }
        catch (Exception e) when (e is SocketException or ArgumentException)
        {
            socket.Dispose();
            bool denied = e is SocketException { SocketErrorCode: SocketError.AccessDenied };
            throw new ServiceAway(denied ? ServiceAway.Reason.Denied : ServiceAway.Reason.NotRunning, $"{Path}: {e.Message}", e);
        }
        catch
        {
            socket.Dispose();
            throw;
        }
    }
}
