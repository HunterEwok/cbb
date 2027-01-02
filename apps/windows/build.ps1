# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# Builds the Windows app on Windows, with the .NET 10 SDK and Rust:
#
#   pwsh apps\windows\build.ps1 [-Arch x64|arm64] [-Version X.Y.Z] [-Out DIR] [-Debug]
#   pwsh apps\windows\build.ps1 -Store [-Arch x64|arm64] [-Version X.Y.Z] [-Out DIR] [-Name N] [-Publisher P]
#   pwsh apps\windows\build.ps1 -Test
#
# The first writes the app for the installer into DIR (dist\windows-app\<arch>
# by default): a folder with cbb-desktop.exe and everything it needs, and with
# THIRD_PARTY_NOTICES. packaging/archive.sh takes that folder when it lies as
# app\ beside cbb.exe. -Store writes the package for the Microsoft Store, with
# the engine inside, which the store signs; -Name and -Publisher are what the
# store gave the app (docs/apps.md, "The Windows app"). -Test runs the tests.
param(
	[ValidateSet('x64', 'arm64')][string]$Arch = 'x64',
	[string]$Version = '0.0.0',
	[string]$Out = '',
	[string]$Name = '',
	[string]$Publisher = '',
	[switch]$Store,
	[switch]$Debug,
	[switch]$Test
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$root = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
$app = Join-Path $PSScriptRoot 'App'

# Runs a program here, where dotnet finds global.json, and stops when it fails.
function Invoke-Tool {
	param([string]$Program, [string[]]$Arguments)
	Push-Location $PSScriptRoot
	try {
		& $Program @Arguments
	} finally {
		Pop-Location
	}
	if ($LASTEXITCODE -ne 0) {
		throw "$Program $($Arguments -join ' ') exited with $LASTEXITCODE"
	}
}

# The Rust library: the core, the shared screens and the QR codes
# (ffi/bind.sh has the same for the phones).
function Build-Library {
	param([string]$Triple, [bool]$Release)
	Invoke-Tool rustup @('target', 'add', $Triple)
	$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $HOME '.cargo' }
	# The C library goes into it: no other computer needs its installer. The
	# paths of this checkout are written as fixed names.
	$env:CARGO_ENCODED_RUSTFLAGS = @('-C', 'target-feature=+crt-static',
		"--remap-path-prefix=$root=/cbb", "--remap-path-prefix=$cargoHome=/cargo") -join [char]0x1f
	# A panic ends at the C functions, which answer it.
	$env:CARGO_PROFILE_RELEASE_PANIC = 'unwind'
	$arguments = @('rustc', '--locked', '-p', 'cbb-ffi', '--lib', '--target', $Triple, '--crate-type', 'cdylib')
	if ($Release) {
		$arguments += '--release'
	}
	try {
		Invoke-Tool cargo $arguments
	} finally {
		Remove-Item Env:CARGO_ENCODED_RUSTFLAGS
	}
	$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $root 'target' }
	Join-Path $target "$Triple\$(if ($Release) { 'release' } else { 'debug' })\cbb_ffi.dll"
}

# The licenses of .NET, of the NuGet packages in the app, and of the crates in
# its library.
function Write-Notices {
	param([string]$Assets, [string]$Triple, [string]$File)
	$line = "`n" + ('=' * 64) + "`n"
	$text = [Text.StringBuilder]::new()
	[void]$text.Append("The Windows app of CBB is free software under the GNU Affero General Public`n")
	[void]$text.Append("License v3.0 only (LICENSE). It is built with the code below, under its own`nlicenses.`n")
	$dotnet = Split-Path (Get-Command dotnet).Source
	if ($env:DOTNET_ROOT) {
		$dotnet = $env:DOTNET_ROOT
	}
	[void]$text.Append("$line.NET`n")
	foreach ($f in 'LICENSE.txt', 'ThirdPartyNotices.txt') {
		[void]$text.Append("`n--- $f`n`n").Append([IO.File]::ReadAllText((Join-Path $dotnet $f)))
	}
	$known = Get-Content -Raw $Assets | ConvertFrom-Json -AsHashtable
	$folders = @($known.packageFolders.Keys)
	$packages = $known.targets.Values | ForEach-Object { $_.GetEnumerator() } |
		Where-Object { $_.Value.type -eq 'package' } | ForEach-Object Key | Sort-Object -Unique
	foreach ($package in $packages) {
		$lib = $known.libraries[$package]
		$dir = $folders | ForEach-Object { Join-Path $_ $lib.path } | Where-Object { Test-Path $_ } | Select-Object -First 1
		$spec = ([xml](Get-Content -Raw (Get-ChildItem $dir -Filter '*.nuspec' | Select-Object -First 1))).package.metadata
		[void]$text.Append($line).Append($package.Replace('/', ' ')).Append("`n")
		foreach ($about in 'copyright', 'authors', 'projectUrl', 'licenseUrl') {
			$node = $spec.SelectSingleNode("*[local-name()='$about']")
			if ($node) {
				[void]$text.Append("${about}: $($node.InnerText)`n")
			}
		}
		$license = $spec.SelectSingleNode("*[local-name()='license']")
		if ($license -and $license.type -eq 'expression') {
			[void]$text.Append("license: $($license.InnerText)`n")
		}
		foreach ($f in Get-ChildItem $dir -File | Where-Object { $_.Name -match '^(license|licence|notice|third.?party)' } | Sort-Object Name) {
			[void]$text.Append("`n--- $($f.Name)`n`n").Append([IO.File]::ReadAllText($f.FullName))
		}
	}
	# Git for Windows has sh, and jq comes with the runners.
	$crates = & sh (Join-Path $root 'packaging/notices.sh') $Triple cbb-ffi
	if ($LASTEXITCODE -ne 0) {
		throw "packaging/notices.sh exited with $LASTEXITCODE"
	}
	[void]$text.Append($line).Append($crates -join "`n").Append("`n")
	[IO.File]::WriteAllText($File, $text.ToString().Replace("`r`n", "`n"))
}

if ($Test) {
	$env:CBB_NATIVE = Split-Path (Build-Library 'x86_64-pc-windows-msvc' $false | Select-Object -Last 1)
	# The service that the tests start lies beside the library: CBB_NATIVE names
	# the folder of both (Tests\Library.cs).
	Invoke-Tool cargo @('build', '--locked', '-p', 'cbb-member', '--target', 'x86_64-pc-windows-msvc')
	$tests = Join-Path $PSScriptRoot 'Tests'
	Invoke-Tool dotnet @('build', $tests, '-c', 'Release')
	$runner = Get-ChildItem (Join-Path $tests 'bin') -Recurse -Filter 'Cbb.Tests.exe' | Sort-Object LastWriteTime | Select-Object -Last 1
	Invoke-Tool $runner.FullName @('--progress', 'off')
	exit 0
}

if (-not $Out) {
	$Out = Join-Path $root "dist\windows-$(if ($Store) { 'store' } else { 'app' })\$Arch"
}
$triple = if ($Arch -eq 'arm64') { 'aarch64-pc-windows-msvc' } else { 'x86_64-pc-windows-msvc' }
$configuration = if ($Debug) { 'Debug' } else { 'Release' }
$library = Build-Library $triple (-not $Debug) | Select-Object -Last 1
$platform = $Arch.Replace('arm', 'ARM')
$common = @('-c', $configuration, "-p:Platform=$platform", "-p:Version=$Version", "-p:NativeLibrary=$library")
if (Test-Path $Out) {
	Remove-Item -Recurse -Force $Out
}
New-Item -ItemType Directory -Force $Out | Out-Null
$Out = (Resolve-Path $Out).Path
if (-not $Store) {
	Invoke-Tool dotnet (@('publish', $app) + $common + @('-o', $Out))
	Write-Notices (Join-Path $app 'obj\project.assets.json') $triple (Join-Path $Out 'THIRD_PARTY_NOTICES')
	Write-Output $Out
	exit 0
}

# The package's own manifest is a copy with the store's name and the version,
# whose fourth number belongs to the store.
$source = Join-Path $app 'Package.appxmanifest'
$kept = [IO.File]::ReadAllText($source)
$manifest = [xml]$kept
$identity = $manifest.Package.Identity
$identity.Version = ($Version -replace '-.*') + '.0'
if ($Name) {
	$identity.Name = $Name
}
if ($Publisher) {
	$identity.Publisher = $Publisher
}
try {
	$manifest.Save($source)
	Invoke-Tool dotnet (@('publish', $app) + $common + @('-p:Store=true', "-p:AppxPackageDir=$Out\"))
} finally {
	[IO.File]::WriteAllText($source, $kept)
}
Write-Output $Out
