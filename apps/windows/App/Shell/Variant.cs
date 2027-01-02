// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using Cbb.Engines;
using Cbb.Local;

namespace Cbb.Shell;

/// <summary>
/// The two builds of the app: the one that the installer puts beside the
/// service, and the one of the Microsoft Store (STORE), which has the engine
/// inside. What else differs the engine says by its capabilities.
/// </summary>
internal static class Variant
{
#if STORE
    /// <summary>It comes as a package of the system, which keeps its folders and updates it.</summary>
    public const bool Packaged = true;

    public static IEngine Engine(WindowsSystem system, AppSettings settings, Log log) => Inside.Engine(system, settings, log);
#else
    public const bool Packaged = false;

    public static IEngine Engine(WindowsSystem system, AppSettings settings, Log log) =>
        new ServiceEngine(new ServiceSocket(ServiceSocket.Default()), new Hello.ForService(() => new Model.Teller(settings, log).Details));
#endif
}
