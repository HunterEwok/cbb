// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

namespace Cbb.Look;

/// <summary>What a theme's surfaces are made of.</summary>
public enum Material
{
    Flat,
    Glass,
    Liquid,
    Metal,
}

/// <summary>A theme's colours for the dark or the light appearance, each 0xRRGGBB (apps/design/tokens.json).</summary>
/// <param name="Line">Borders, dividers and the outline of what is off.</param>
public sealed record Palette(
    bool Dark, uint Background, uint Surface, uint Grid, uint Line, uint Text, uint TextDim, uint Accent, uint OnAccent, uint Danger);

/// <summary>What a theme draws besides its colours. The system's own controls keep the system's faces.</summary>
/// <param name="Stroke">The width of its lines; 0 for none.</param>
/// <param name="Grid">Large surfaces show a grid, as a drawing sheet does.</param>
/// <param name="DashedOff">Something off or waiting is dashed.</param>
/// <param name="UpperLabels">Small labels are in capitals.</param>
public sealed record Style(
    string Display, string Body, string Mono, double Button, double Card, double Tile, double Chip, double Stroke, Material Material,
    bool Grid, bool DashedOff, bool UpperLabels)
{
    public bool IsGlass => Material is Material.Glass or Material.Liquid;
}

/// <summary>One of the themes that the person picks in Settings.</summary>
public sealed record Theme(string Name, Style Style, Palette Dark, Palette Light)
{
    public static Theme Named(string name) => Tokens.Themes.FirstOrDefault(t => t.Name == name) ?? Tokens.Themes[0];
}
