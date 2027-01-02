// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Runtime.CompilerServices;
using System.Text;
using Cbb.Api.V1;

namespace Cbb.Model;

/// <summary>Why the files that a person picked do not go.</summary>
public sealed class FilesRefused : Exception
{
    public FilesRefused(Reason why, string details = "", Exception? cause = null) : base($"{why}: {details}", cause) => Why = why;

    public enum Reason
    {
        /// <summary>There is no file and no folder among them.</summary>
        Nothing,
        TooLarge,
        TooMany,

        /// <summary>A path, or all of them together, is longer than a copy takes.</summary>
        LongPath,

        /// <summary>It cannot be read, or changed while it was read.</summary>
        Unread,
    }

    public Reason Why { get; }
}

/// <summary>
/// The files and folders that a person picked, as one copy of files carries
/// them (docs/protocol.md, section 1): each under a name that every system
/// takes, a folder with all that is in it. Links and devices are neither
/// followed nor sent.
/// </summary>
public sealed class FileTree
{
    /// <summary>The largest copy, all its files together, as in the core.</summary>
    public const long MaxSize = 1L << 30;

    /// <summary>The most files and folders of a copy, and the most bytes of all their paths.</summary>
    public const int MaxParts = 10_000;
    public const int MaxPaths = 2 << 20;

    private readonly HashSet<string> _names = [];
    private long _size;
    private int _paths;

    public FileTree(IEnumerable<string> paths)
    {
        foreach (string path in paths)
        {
            Add(Path.TrimEndingDirectorySeparator(path), "", _names);
        }
        if (Parts.Count == 0)
        {
            throw new FilesRefused(FilesRefused.Reason.Nothing);
        }
    }

    /// <summary>The files and folders as the engine and the screens take them, each with where it is.</summary>
    public List<MediaPart> Parts { get; } = [];

    private void Add(string file, string folder, HashSet<string> taken)
    {
        string name = Path.GetFileName(file);
        FileAttributes what;
        long size = 0;
        try
        {
            what = File.GetAttributes(file);
            if ((what & (FileAttributes.Directory | FileAttributes.ReparsePoint | FileAttributes.Device)) == 0)
            {
                size = new FileInfo(file).Length;
            }
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException)
        {
            throw new FilesRefused(FilesRefused.Reason.Unread, $"{name}: {e.Message}", e);
        }
        if ((what & FileAttributes.ReparsePoint) != 0 && !Placeholder(file))
        {
            return;
        }
        if ((what & FileAttributes.Device) != 0)
        {
            return;
        }
        string path = folder + FileNames.Free(name.Length == 0 ? file : name, taken);
        bool dir = (what & FileAttributes.Directory) != 0;
        if (!dir && size == 0 && (what & FileAttributes.ReparsePoint) != 0)
        {
            size = new FileInfo(file).Length;
        }
        Put(path, file, dir, size);
        if (!dir)
        {
            return;
        }
        string[] found;
        try
        {
            found = Directory.GetFileSystemEntries(file);
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException)
        {
            throw new FilesRefused(FilesRefused.Reason.Unread, $"{path}: {e.Message}", e);
        }
        Array.Sort(found, StringComparer.Ordinal);
        // Two names may become one, as "a:b" and "a_b" do.
        var inside = new HashSet<string>();
        foreach (string child in found)
        {
            Add(child, path + "/", inside);
        }
    }

    /// <summary>A file of a cloud folder such as OneDrive is a reparse point too, but no link.</summary>
    private static bool Placeholder(string file) => new FileInfo(file).LinkTarget is null && OperatingSystem.IsWindows();

    private void Put(string path, string file, bool dir, long size)
    {
        _paths += Encoding.UTF8.GetByteCount(path);
        if (!FileNames.PathFits(path) || _paths > MaxPaths)
        {
            throw new FilesRefused(FilesRefused.Reason.LongPath, path);
        }
        if (Parts.Count >= MaxParts)
        {
            throw new FilesRefused(FilesRefused.Reason.TooMany);
        }
        _size += size;
        if (_size > MaxSize)
        {
            throw new FilesRefused(FilesRefused.Reason.TooLarge, $"{_size} bytes");
        }
        Parts.Add(new MediaPart { Path = path, File = file, Dir = dir, Size = (ulong)size });
    }

    /// <summary>The bytes of a file, at most a mebibyte at a time; one that has not as many as it had throws.</summary>
    public static async IAsyncEnumerable<ReadOnlyMemory<byte>> Read(MediaPart part, [EnumeratorCancellation] CancellationToken stop)
    {
        FileStream file;
        try
        {
            file = new FileStream(part.File, FileMode.Open, FileAccess.Read, FileShare.ReadWrite | FileShare.Delete, 1 << 16, useAsync: true);
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException)
        {
            throw new FilesRefused(FilesRefused.Reason.Unread, $"{part.Path}: {e.Message}", e);
        }
        await using (file.ConfigureAwait(false))
        {
            var buffer = new byte[1 << 20];
            long left = (long)part.Size;
            while (left > 0)
            {
                int n;
                try
                {
                    n = await file.ReadAsync(buffer.AsMemory(0, (int)Math.Min(left, buffer.Length)), stop).ConfigureAwait(false);
                }
                catch (IOException e)
                {
                    throw new FilesRefused(FilesRefused.Reason.Unread, $"{part.Path}: {e.Message}", e);
                }
                if (n == 0)
                {
                    throw new FilesRefused(FilesRefused.Reason.Unread, $"{part.Path}: it got shorter by {left} bytes");
                }
                left -= n;
                yield return buffer.AsMemory(0, n);
            }
        }
    }
}
