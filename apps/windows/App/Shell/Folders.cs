// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

namespace Cbb.Shell;

internal static class Folders
{
    private static readonly Guid s_downloads = new("374DE290-123F-4565-9164-39C4925E467B");
    private static readonly Guid s_programs = new("905E63B6-C1BF-494E-B29C-65B732D3D21A");
    private static readonly Guid s_system = new("1AC14E77-02E7-4E5D-B744-2EB1AE5198B7");

    /// <summary>The settings and the log, of this user on this computer.</summary>
    public static string Own { get; } = Variant.Packaged
        ? Windows.Storage.ApplicationData.Current.LocalFolder.Path
        : Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "cbb", "app");

    /// <summary>Files for a moment.</summary>
    public static string Incoming => Path.Combine(Own, "incoming");

    public static string Downloads => Known(s_downloads) ?? Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), "Downloads");

    /// <summary>The installed cbb. Windows itself says where programs are: another program may set an environment variable.</summary>
    public static string Cbb => Path.Combine(Known(s_programs) ?? throw new DirectoryNotFoundException("Windows named no Program Files"), "cbb", "cbb.exe");

    public static string PowerShell => Path.Combine(
        Known(s_system) ?? throw new DirectoryNotFoundException("Windows named no system folder"), "WindowsPowerShell", "v1.0", "powershell.exe");

    private static unsafe string? Known(Guid folder)
    {
        char* path = null;
        int failed = Native.SHGetKnownFolderPath(&folder, 0, 0, &path);
        try
        {
            return failed == 0 ? new string(path) : null;
        }
        finally
        {
            Native.CoTaskMemFree(path);
        }
    }
}
