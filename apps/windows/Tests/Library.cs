// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Runtime.CompilerServices;

namespace Cbb.Tests;

/// <summary>Where the tests find the app's Rust library and the service: the folder of a cargo build, which CBB_NATIVE names.</summary>
internal static class Library
{
    public static string Folder { get; } = Environment.GetEnvironmentVariable("CBB_NATIVE") is { Length: > 0 } folder
        ? folder : throw new InvalidOperationException("CBB_NATIVE names no folder with the library (apps/windows/test.sh)");

    /// <summary>The program that runs the service.</summary>
    public static string Cbb { get; } = Path.Combine(Folder, OperatingSystem.IsWindows() ? "cbb.exe" : "cbb");

#pragma warning disable CA2255 // Before any test: the app's library looks for it once.
    [ModuleInitializer]
#pragma warning restore CA2255
    internal static void Begin() => Engines.Native.Folder = Folder;
}
