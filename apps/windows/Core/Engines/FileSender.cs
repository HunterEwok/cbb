// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Net.Sockets;
using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;
using Cbb.Api.V1;
using Cbb.Model;

namespace Cbb.Engines;

/// <summary>
/// Files and folders of this computer for one device of the group, which
/// saves them (docs/apps.md, "Files on phones and tablets"). The app reads
/// them as its user, since the service opens no file that a program names,
/// and hands their bytes over the control socket (docs/core-api.md,
/// <c>send_media</c>).
/// </summary>
public sealed class FileSender(ServiceSocket socket)
{
    private const int MaxHeader = 64 << 10;

    /// <summary>Returns once the device has them all. How far they are the service tells every app (<c>clip_files_moving</c>).</summary>
    public async Task Send(ClipSendMedia files, CancellationToken stop)
    {
        await using var stream = await socket.Connect(stop).ConfigureAwait(false);
        JsonObject answer;
        try
        {
            await Write(files, stream, stop).ConfigureAwait(false);
            answer = await Answer(stream, stop).ConfigureAwait(false);
        }
        catch (FilesRefused e)
        {
            throw new EngineError("clip/files", Error.Types.Kind.Failed, "The files cannot be read.", e.Message);
        }
        catch (Exception e) when (e is IOException or SocketException)
        {
            // The service may have refused them midway and said why.
            try
            {
                answer = await Answer(stream, stop).ConfigureAwait(false);
            }
            catch (Exception) when (!stop.IsCancellationRequested)
            {
                throw new ServiceAway(ServiceAway.Reason.Broken, e.Message, e);
            }
        }
        if (Refused(answer) is { } why)
        {
            throw why;
        }
    }

    /// <summary>The request with its files, message by message: each part, then its bytes, and the end.</summary>
    private static async Task Write(ClipSendMedia files, Stream to, CancellationToken stop)
    {
        await Message(to, "send_media", new JsonObject { ["device"] = Convert.ToHexStringLower(files.Device.Span) }, default, stop).ConfigureAwait(false);
        foreach (var part in files.Parts)
        {
            var what = new JsonObject { ["path"] = part.Path };
            if (part.Dir)
            {
                what["dir"] = true;
            }
            else
            {
                what["size"] = part.Size;
            }
            await Message(to, "part", new JsonObject { ["part"] = what }, default, stop).ConfigureAwait(false);
            if (part.Dir)
            {
                continue;
            }
            await foreach (var bytes in FileTree.Read(part, stop).ConfigureAwait(false))
            {
                await Message(to, "data", [], bytes, stop).ConfigureAwait(false);
            }
        }
        await Message(to, "part", new JsonObject { ["done"] = true }, default, stop).ConfigureAwait(false);
    }

    private static async Task Message(Stream to, string op, JsonObject args, ReadOnlyMemory<byte> payload, CancellationToken stop)
    {
        var line = new JsonObject { ["op"] = op, ["args"] = args, ["len"] = payload.Length };
        await to.WriteAsync(Encoding.UTF8.GetBytes(line.ToJsonString() + "\n"), stop).ConfigureAwait(false);
        if (!payload.IsEmpty)
        {
            await to.WriteAsync(payload, stop).ConfigureAwait(false);
        }
    }

    private static async Task<JsonObject> Answer(Stream from, CancellationToken stop)
    {
        var line = new List<byte>();
        var one = new byte[1];
        while (await from.ReadAsync(one, stop).ConfigureAwait(false) == 1 && one[0] != '\n')
        {
            line.Add(one[0]);
            if (line.Count > MaxHeader)
            {
                throw new ServiceAway(ServiceAway.Reason.Broken, "the header of an answer is too long");
            }
        }
        if (line.Count == 0)
        {
            throw new ServiceAway(ServiceAway.Reason.Broken, "the service closed the connection");
        }
        try
        {
            return JsonNode.Parse(line.ToArray()) as JsonObject ?? throw new JsonException("no object");
        }
        catch (JsonException e)
        {
            throw new ServiceAway(ServiceAway.Reason.Broken, "the header of an answer does not read: " + e.Message, e);
        }
    }

    /// <summary>
    /// Why the files did not go; null when they did. A device's refusal comes
    /// with its word, and the details of an engine's error begin with its
    /// code: the app has its own words for both.
    /// </summary>
    public static EngineError? Refused(JsonObject answer)
    {
        string Text(string key) => answer[key] is JsonValue v && v.TryGetValue(out string? s) ? s : "";
        string error = Text("error");
        if (error.Length == 0)
        {
            return null;
        }
        string details = Text("details");
        if (Text("why") is { Length: > 0 } why)
        {
            return new EngineError("command/" + why, Error.Types.Kind.Refused, error, details);
        }
        string code = details.Split(':', ' ')[0];
        return new EngineError(code.Contains('/') ? code : "service/refused", Error.Types.Kind.Failed, error, details);
    }
}
