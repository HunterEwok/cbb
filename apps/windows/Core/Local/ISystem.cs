// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using Cbb.Api.V1;

namespace Cbb.Local;

/// <summary>
/// What the app asks of the system it runs on. The model and the views know
/// nothing else of Windows, so the tests give them another one.
/// </summary>
public interface ISystem
{
    /// <summary>The files, or the folder, that the person chose to send; none when they closed the picker.</summary>
    Task<IReadOnlyList<string>> PickFiles(bool folder);

    /// <summary>The file with an invitation that the person chose.</summary>
    Task<string?> PickInvitation();

    /// <summary>Hands an invitation to another app or person through the system's own sheet.</summary>
    Task ShareInvitation(string text);

    void CopyText(string text);

    /// <summary>Keeps what the person allows a remote paste in their session. Throws when that does not work.</summary>
    void AllowEnter(PasteConsent consent);

    /// <summary>
    /// Has the administrator allow the service what it needs and may not yet,
    /// and says whether one had to be asked. Throws <see cref="Engines.CancelledByPerson"/>
    /// when the person did not allow it, a <see cref="Model.SaidError"/> when it
    /// did not work.
    /// </summary>
    Task<bool> Allow(Allowance what);

    void Browse(Uri link);

    /// <summary>A camera is there, and the person did not forbid it.</summary>
    bool HasCamera { get; }

    /// <summary>The app installs its updates itself; a store does it for the app that came from there.</summary>
    bool UpdatesItself { get; }

    /// <summary>
    /// Installs the newest release that the group passed around, as the
    /// administrator, and opens the new app. Throws <see cref="Engines.CancelledByPerson"/>
    /// when the person did not allow it, a <see cref="Model.SaidError"/> when it
    /// did not work.
    /// </summary>
    Task Update();

    /// <summary>The app opens when the person signs in; null where that is not the app's to say.</summary>
    bool? OpensAtSignIn { get; set; }

    /// <summary>A notification for a command that this computer refused, which needs the person.</summary>
    void Notify(Notice refusal, string text, bool canAllow);

    /// <summary>Takes back the notifications of notices that are gone.</summary>
    void TakeBack(IEnumerable<string> ids);

    /// <summary>Prints the recovery sheet; the system's own printers save it as a PDF too.</summary>
    Task PrintRecovery(IReadOnlyList<string> lines, IReadOnlyList<string> modules);

    /// <summary>The person's folder of downloads; the service puts files that came there by itself.</summary>
    string Downloads { get; }

    /// <summary>A folder of the app in which the engine inside it leaves files for a moment.</summary>
    string Incoming { get; }
}
