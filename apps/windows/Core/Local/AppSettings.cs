// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Text.Json;
using System.Text.Json.Nodes;

namespace Cbb.Local;

/// <summary>What the app keeps for itself on this computer: a JSON file of the user's.</summary>
public sealed class AppSettings
{
    private readonly string? _file;
    private readonly Action<string> _log;
    private readonly JsonObject _values;

    /// <param name="file">Where they lie; null keeps them only while the app runs.</param>
    public AppSettings(string? file, Action<string> log)
    {
        (_file, _log, _values) = (file, log, []);
        try
        {
            if (file is not null && File.Exists(file))
            {
                _values = JsonNode.Parse(File.ReadAllBytes(file)) as JsonObject ?? [];
            }
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException or JsonException)
        {
            // The app goes on with what a new one has.
            log($"the settings of the app do not read, {file}: {e.Message}");
        }
    }

    /// <summary>"system", "dark" or "light".</summary>
    public string Appearance { get => Text("appearance", "system"); set => Set("appearance", value); }

    public string Theme { get => Text("theme", Look.Tokens.Themes[0].Name); set => Set("theme", value); }

    /// <summary>The language of the app by its code; empty for the system's.</summary>
    public string Language { get => Text("language", ""); set => Set("language", value); }

    /// <summary>"tiles", "list" or "orbit".</summary>
    public string Layout { get => Text("layout", "tiles"); set => Set("layout", value); }

    /// <summary>"auto", "normal" or "large".</summary>
    public string TileSize { get => Text("tileSize", "auto"); set => Set("tileSize", value); }

    /// <summary>The sheet before joining is not shown again (JN3).</summary>
    public bool SkipsJoinNotice { get => Flag("skipJoinNotice") == true; set => Set("skipJoinNotice", value); }

    /// <summary>The advanced rows of Settings show.</summary>
    public bool Advanced { get => Flag("advanced") == true; set => Set("advanced", value); }

    /// <summary>The person closed the card about a lost device.</summary>
    public bool LostPhoneClosed { get => Flag("lostPhoneClosed") == true; set => Set("lostPhoneClosed", value); }

    /// <summary>Show error details; null follows the build.</summary>
    public bool? ErrorDetails { get => Flag("errorDetails"); set => Set("errorDetails", value); }

    /// <summary>The person agreed once to sync over the internet (HM8).</summary>
    public bool AgreedInternet { get => Flag("agreedInternet") == true; set => Set("agreedInternet", value); }

    /// <summary>The notices that the person closed here (NT).</summary>
    public IReadOnlyList<string> ClosedNotices { get => List("closedNotices"); set => Set("closedNotices", value); }

    /// <summary>The refusals that were notifications already.</summary>
    public IReadOnlyList<string> NotifiedRefusals { get => List("notifiedRefusals"); set => Set("notifiedRefusals", value); }

    /// <summary>The engine inside the app: the name of this device.</summary>
    public string DeviceName { get => Text("deviceName", ""); set => Set("deviceName", value); }

    /// <summary>The engine inside the app: the names of the keys of Windows Hello that seal the keys of the group's owner.</summary>
    public IReadOnlyList<string> OwnerKeys { get => List("ownerKeys"); set => Set("ownerKeys", value); }

    private string Text(string key, string none) => _values[key] is JsonValue v && v.TryGetValue(out string? s) ? s : none;

    private bool? Flag(string key) => _values[key] is JsonValue v && v.TryGetValue(out bool b) ? b : null;

    private List<string> List(string key) =>
        _values[key] is JsonArray a ? [.. a.Select(n => n is JsonValue v && v.TryGetValue(out string? s) ? s : "").Where(s => s.Length > 0)] : [];

    private void Set(string key, IReadOnlyList<string> value) => Set(key, new JsonArray([.. value.Select(s => (JsonNode)JsonValue.Create(s))]));

    private void Set(string key, string value) => Set(key, JsonValue.Create(value));

    private void Set(string key, bool? value) => Set(key, value is { } b ? JsonValue.Create(b) : null);

    private void Set(string key, JsonNode? value)
    {
        if (JsonNode.DeepEquals(_values[key], value))
        {
            return;
        }
        if (value is null)
        {
            _values.Remove(key);
        }
        else
        {
            _values[key] = value;
        }
        if (_file is null)
        {
            return;
        }
        try
        {
            Directory.CreateDirectory(Path.GetDirectoryName(_file)!);
            // Whole or not at all.
            string next = _file + ".new";
            File.WriteAllText(next, _values.ToJsonString(new JsonSerializerOptions { WriteIndented = true, TypeInfoResolver = null }));
            File.Move(next, _file, overwrite: true);
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException)
        {
            _log($"the settings of the app are not kept, {_file}: {e.Message}");
        }
    }
}
