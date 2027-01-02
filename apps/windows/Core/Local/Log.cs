// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

namespace Cbb.Local;

/// <summary>
/// The app's log: a file of the user's that stays small. What the person is
/// told of an error stands here with its cause. No key and no copy comes here.
/// </summary>
public sealed class Log(string? file)
{
    private const long Most = 1 << 20;
    private readonly Lock _lock = new();

    /// <summary>Where the log is, for the person who looks for it.</summary>
    public string? File => file;

    /// <summary>Each line as it comes, for a debugger and for the tests.</summary>
    public Action<string> Also { get; set; } = line => System.Diagnostics.Debug.WriteLine(line);

    public void Write(string text)
    {
        Also(text);
        if (file is null)
        {
            return;
        }
        string line = $"{DateTimeOffset.Now:yyyy-MM-dd HH:mm:ss.fff zzz} {text.ReplaceLineEndings("\n  ")}\n";
        lock (_lock)
        {
            try
            {
                Directory.CreateDirectory(Path.GetDirectoryName(file)!);
                if (new FileInfo(file) is { Exists: true, Length: > Most })
                {
                    System.IO.File.Move(file, file + ".old", overwrite: true);
                }
                System.IO.File.AppendAllText(file, line);
            }
            catch (Exception e) when (e is IOException or UnauthorizedAccessException)
            {
                // A full disk stops no work of the app.
                Also("the log does not write: " + e.Message);
            }
        }
    }
}
