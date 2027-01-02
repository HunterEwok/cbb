// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Runtime.CompilerServices;
using System.Text.Json.Nodes;
using Cbb.Api.V1;
using Google.Protobuf;

namespace Cbb.Tests;

/// <summary>What one step of an example gives the logic, and the screen that the example expects of it.</summary>
public sealed record ExampleStep(ScreenInput Input, Screen? Expected);

/// <summary>An example of a shared screen: what goes in, one after another.</summary>
public sealed record Example(string File, string Name, IReadOnlyList<ScreenInput> Begins, IReadOnlyList<ExampleStep> Steps);

/// <summary>The examples of the shared screens (screens/examples, docs/screens.md).</summary>
internal static class Examples
{
    private static readonly JsonParser s_json = new(JsonParser.Settings.Default);

    public static string Repository([CallerFilePath] string here = "") => Path.GetFullPath(Path.Combine(Path.GetDirectoryName(here)!, "../../.."));

    public static IEnumerable<string> Files => Directory.GetFiles(Path.Combine(Repository(), "screens/examples"), "*.json").Select(f => Path.GetFileNameWithoutExtension(f)).Order();

    public static IReadOnlyList<Example> Read(string file)
    {
        var all = JsonNode.Parse(File.ReadAllText(Path.Combine(Repository(), "screens/examples", file + ".json")))!;
        return [.. all["examples"]!.AsArray().Select(e => new Example(
            file, (string)e!["name"]!,
            e["begin"] is { } begin ? [.. all["begins"]![(string)begin!]!.AsArray().Select(i => s_json.Parse<ScreenInput>(i!.ToJsonString()))] : [],
            [.. e["steps"]!.AsArray().Select(s => new ExampleStep(
                s_json.Parse<ScreenInput>(s!["in"]!.ToJsonString()), s["screen"] is { } screen ? s_json.Parse<Screen>(screen.ToJsonString()) : null))]))];
    }
}
