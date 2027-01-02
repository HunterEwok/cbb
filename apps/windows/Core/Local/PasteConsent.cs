// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Text.Json.Nodes;

namespace Cbb.Local;

/// <summary>
/// What the person allows a remote paste in their own session beyond putting
/// text in, beside the service's switches: the service cannot have the session
/// press Enter on its own word (member/src/actions.rs, PasteConsent).
/// </summary>
/// <param name="NoLockCheck">Also where nothing tells whether the session is locked.</param>
public readonly record struct PasteConsent(bool Enter, bool NoLockCheck = false)
{
    /// <summary>
    /// Keeps it where the session's helper of the service reads it, whole or
    /// not at all: the folder is cbb in the person's own settings.
    /// </summary>
    public void Keep(string folder)
    {
        Directory.CreateDirectory(folder);
        string file = Path.Combine(folder, "paste-consent.json");
        File.WriteAllText(file + ".new", new JsonObject { ["enter"] = Enter, ["no_lock_check"] = NoLockCheck }.ToJsonString());
        File.Move(file + ".new", file, overwrite: true);
    }
}
