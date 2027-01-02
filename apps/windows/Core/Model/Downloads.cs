// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using Cbb.Api.V1;

namespace Cbb.Model;

/// <summary>Files of other devices on their way from the engine into the person's Downloads.</summary>
public static class Downloads
{
    /// <summary>
    /// Moves the parts into the folder and gives what stands there now: each
    /// file and each whole folder under a name that was free. Their names come
    /// from another device, so each is cleaned, and none leads out of the
    /// folder.
    /// </summary>
    public static IReadOnlyList<string> Take(IEnumerable<MediaPart> parts, string into)
    {
        Directory.CreateDirectory(into);
        HashSet<string> taken = new(Directory.EnumerateFileSystemEntries(into).Select(f => Path.GetFileName(f)), StringComparer.OrdinalIgnoreCase);
        Dictionary<string, string> roots = [];
        foreach (var part in parts)
        {
            string[] names = [.. part.Path.Split('/', '\\').Where(n => n.Length > 0 && n is not ("." or ".."))];
            string first = names.FirstOrDefault("");
            if (!roots.TryGetValue(first, out string? root))
            {
                root = FileNames.Free(first, taken);
                roots[first] = root;
            }
            string path = Path.Combine([into, root, .. names.Skip(1).Select(n => FileNames.Saved(FileNames.Clean(n)))]);
            if (part.Dir)
            {
                Directory.CreateDirectory(path);
                continue;
            }
            Directory.CreateDirectory(Path.GetDirectoryName(path)!);
            if (part.File.Length > 0)
            {
                File.Move(part.File, path, overwrite: false);
            }
            else
            {
                using var file = new FileStream(path, FileMode.CreateNew);
                part.Data.WriteTo(file);
            }
        }
        return [.. roots.Values];
    }
}
