// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Text;

namespace Cbb.Engines;

/// <summary>
/// The app's one Rust library: the shared screens, the QR codes, and the core
/// for the engine inside the app.
/// </summary>
public static unsafe partial class Native
{
    public const string Core = "cbb_ffi";

    /// <summary>
    /// The folder of the library when it is not beside the app: only the tests
    /// say one. A variable of the environment would let another program give
    /// the app a library of its own.
    /// </summary>
    internal static string? Folder { get; set; }

#pragma warning disable CA2255 // The one place where the app's library is found.
    [ModuleInitializer]
#pragma warning restore CA2255
    internal static void Begin() => NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, Resolve);

    private static nint Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        string file = OperatingSystem.IsWindows() ? name + ".dll" : OperatingSystem.IsMacOS() ? $"lib{name}.dylib" : $"lib{name}.so";
        // Its whole path, so that no other folder can slip in another one.
        return NativeLibrary.Load(Path.Combine(Folder ?? AppContext.BaseDirectory, file));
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
    internal static partial byte* cbb_qr_read(byte* gray, nuint width, nuint height, nuint stride, out nuint length);

    [LibraryImport(Core)]
    internal static partial byte* cbb_qr_make(byte* text, nuint size, out nuint length);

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
