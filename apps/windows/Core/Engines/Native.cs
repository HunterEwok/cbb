// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Text;

namespace Cbb.Engines;

/// <summary>
/// The Rust libraries of the app. The one with the service has
/// <c>cbb_screens</c> alone, without the core; the one with the engine inside
/// has the core's <c>cbb_ffi</c>, in which the same functions are.
/// </summary>
public static unsafe partial class Native
{
    public const string Core = "cbb_ffi";

    /// <summary>The folder of the libraries when they are not beside the app, as in the tests.</summary>
    private static readonly string? Folder = Environment.GetEnvironmentVariable("CBB_NATIVE");

    private static readonly Lazy<nint> Ffi = new(() => Find(Core));

    /// <summary>Whether the engine can run inside this app.</summary>
    public static bool HasCore => Ffi.Value != 0;

#pragma warning disable CA2255 // The one place where the app's libraries are found.
    [ModuleInitializer]
#pragma warning restore CA2255
    internal static void Begin() => NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, Resolve);

    private static nint Resolve(string name, Assembly assembly, DllImportSearchPath? path) =>
        name == Core ? Ffi.Value : Find(name) is var alone and not 0 ? alone : name == Screens.ScreenLibrary.Name ? Ffi.Value : 0;

    private static nint Find(string name)
    {
        string file = OperatingSystem.IsWindows() ? name + ".dll" : OperatingSystem.IsMacOS() ? $"lib{name}.dylib" : $"lib{name}.so";
        return NativeLibrary.TryLoad(Path.Combine(Folder ?? AppContext.BaseDirectory, file), out nint library) ? library : 0;
    }

    /// <summary>The bytes that the core answered, which go back to it.</summary>
    internal static byte[] Taken(byte* answer, nuint length)
    {
        if (answer == null)
        {
            return [];
        }
        try
        {
            return new ReadOnlySpan<byte>(answer, (int)length).ToArray();
        }
        finally
        {
            cbb_free(answer, length);
        }
    }

    /// <summary>What broke in the core, when it could answer nothing; empty when nothing did.</summary>
    internal static string LastPanic()
    {
        byte* answer = cbb_last_panic(out nuint length);
        return Encoding.UTF8.GetString(Taken(answer, length));
    }

    [LibraryImport(Core)]
    internal static partial void cbb_free(byte* answer, nuint length);

    [LibraryImport(Core)]
    internal static partial byte* cbb_last_panic(out nuint length);

    [LibraryImport(Core)]
    internal static partial nint cbb_engine_open(byte* config, nuint length, Host* host, out byte* answer, out nuint answerLength);

    [LibraryImport(Core)]
    internal static partial byte* cbb_engine_call(nint engine, byte* request, nuint length, out nuint answerLength);

    [LibraryImport(Core)]
    internal static partial void cbb_engine_close(nint engine);

    /// <summary>cbb_host of ffi/include/cbb_core.h; a null callback is a host without it.</summary>
    [StructLayout(LayoutKind.Sequential)]
    internal struct Host
    {
        public nint Context;
        public delegate* unmanaged[Cdecl]<nint, byte*, nuint, void> Event;
        public delegate* unmanaged[Cdecl]<nint, byte*, nuint, void> Log;
        public delegate* unmanaged[Cdecl]<nint, byte*, nuint, byte*, nuint, nuint*, int> Transmit;
        public delegate* unmanaged[Cdecl]<nint, int, byte*, nuint, byte*, nuint*, int> Owner;
        public nint ChipMake;
        public nint ChipSign;
        public nint ChipCancel;
        public nint ChipKeepOnly;
    }
}
