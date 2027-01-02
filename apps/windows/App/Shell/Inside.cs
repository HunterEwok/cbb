// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Net.NetworkInformation;
using System.Security.Cryptography;
using Cbb.Api.V1;
using Cbb.Engines;
using Cbb.Local;
using Cbb.Model;
using Microsoft.Win32;
using static Cbb.Texts.Words;

namespace Cbb.Shell;

/// <summary>
/// What this computer gives to the engine inside the app: its keys, the
/// clipboard, the questions to the person, and the news of the network and of
/// its sleep (docs/api.md, "The engine inside the app").
/// </summary>
internal sealed class Inside : IInsideHost, ISurroundings
{
    private readonly WindowsSystem _system;
    private readonly AppSettings _settings;
    private readonly Log _log;
    private readonly OwnerSeal _seal;
    private readonly Card _card;
    private readonly string _folder = Path.Combine(Folders.Own, "engine");

    private Inside(WindowsSystem system, AppSettings settings, Log log) =>
        (_system, _settings, _log, _seal, _card) = (system, settings, log, new OwnerSeal(settings), new Card(log.Write));

    public static IEngine Engine(WindowsSystem system, AppSettings settings, Log log)
    {
        var inside = new Inside(system, settings, log);
        Directory.CreateDirectory(inside._folder);
        // What an app that ended in between left there.
        if (Directory.Exists(Folders.Incoming))
        {
            Directory.Delete(Folders.Incoming, recursive: true);
        }
        var engine = new AloneEngine(new InsideEngine(inside.Config, inside), inside, log.Write);
        NetworkChange.NetworkAddressChanged += (_, _) => _ = engine.NetworkChanged();
        SystemEvents.PowerModeChanged += (_, args) =>
        {
            if (args.Mode != PowerModes.StatusChange)
            {
                _ = engine.Sleeps(args.Mode == PowerModes.Suspend);
            }
        };
        return engine;
    }

    private EngineConfig Config()
    {
        var (key, hardware) = new FolderKey(_folder, _log.Write).Read();
        var config = new EngineConfig
        {
            Dir = _folder, Name = DeviceName.Of(_settings.DeviceName.Length > 0 ? _settings.DeviceName : Environment.MachineName),
            Os = "windows", OsVersion = Environment.OSVersion.Version.ToString(3), Version = Version,
            Errors = new Teller(_settings, _log).Details ? ErrorMode.Debug : ErrorMode.Release,
            FolderKey = Google.Protobuf.ByteString.CopyFrom(key), KeysInFile = !hardware,
        };
        config.Host.AddRange(["media.receive", "recovery.card"]);
        CryptographicOperations.ZeroMemory(key);
        return config;
    }

    public void Log(string line) => _log.Write(line);

    public bool KeepsOwnerKeys => Hello.IsSetUp().GetAwaiter().GetResult();

    public byte[] OwnerKeys(bool open, ReadOnlySpan<byte> bytes) => open ? _seal.Open(bytes) : _seal.Seal(bytes);

    public byte[]? Transmit(ReadOnlySpan<byte> apdu) => _card.Transmit(apdu);

    public IBoard Board { get; } = new Board();

    public bool HasCamera => _system.HasCamera;

    public Task Confirm() => _system.OnWindow(window => Hello.Ask(window, T("Confirm the change to your group")));

    public string NewFolder()
    {
        string folder = Path.Combine(Folders.Incoming, Guid.NewGuid().ToString("N"));
        Directory.CreateDirectory(folder);
        return folder;
    }

    public void GroupEnded() => _ = Task.Run(async () =>
    {
        try
        {
            await _seal.Forget().ConfigureAwait(false);
        }
        catch (Exception e)
        {
            _log.Write("the keys of the group's owner stay: " + e);
        }
    });

    public string Model
    {
        get
        {
            using var bios = Registry.LocalMachine.OpenSubKey(@"HARDWARE\DESCRIPTION\System\BIOS");
            return $"{bios?.GetValue("SystemManufacturer")} {bios?.GetValue("SystemProductName")}".Trim();
        }
    }

    public string Version => WindowsSystem.Version;
}

/// <summary>
/// The key under which the engine's files are sealed. The security chip of
/// the computer wraps it where there is one; else Windows does, for this user.
/// The file alone, as a backup carries it, opens nothing.
/// </summary>
internal sealed class FolderKey(string folder, Action<string> log)
{
    private const string Chip = "tools.cbb.folder";
    private static readonly CngProvider s_provider = new("Microsoft Platform Crypto Provider");
    private static readonly RSAEncryptionPadding s_padding = RSAEncryptionPadding.OaepSHA256;
    private readonly string _byChip = Path.Combine(folder, "folder-key.tpm"), _byUser = Path.Combine(folder, "folder-key");

    /// <summary>The key, and whether the hardware keeps it. An empty one while Windows does not open it: the engine is asked again later.</summary>
    public (byte[] Key, bool Hardware) Read()
    {
        try
        {
            if (File.Exists(_byChip))
            {
                using var chip = CngKey.Open(Chip, s_provider);
                using var rsa = new RSACng(chip);
                return (rsa.Decrypt(File.ReadAllBytes(_byChip), s_padding), true);
            }
            if (File.Exists(_byUser))
            {
                return (ProtectedData.Unprotect(File.ReadAllBytes(_byUser), null, DataProtectionScope.CurrentUser), false);
            }
        }
        catch (Exception e) when (e is CryptographicException or IOException or UnauthorizedAccessException)
        {
            log("the key of the engine's folder does not open: " + e);
            return ([], File.Exists(_byChip));
        }
        byte[] key = RandomNumberGenerator.GetBytes(32);
        try
        {
            var how = new CngKeyCreationParameters { Provider = s_provider, KeyCreationOptions = CngKeyCreationOptions.OverwriteExistingKey, ExportPolicy = CngExportPolicies.None };
            how.Parameters.Add(new CngProperty("Length", BitConverter.GetBytes(2048), CngPropertyOptions.None));
            using var chip = CngKey.Create(CngAlgorithm.Rsa, Chip, how);
            using var rsa = new RSACng(chip);
            byte[] wrapped = rsa.Encrypt(key, s_padding);
            if (rsa.Decrypt(wrapped, s_padding).AsSpan().SequenceEqual(key))
            {
                Write(_byChip, wrapped);
                return (key, true);
            }
        }
        catch (Exception e) when (e is CryptographicException or PlatformNotSupportedException)
        {
            log("no security chip keeps the key of the engine's folder: " + e.Message);
        }
        Write(_byUser, ProtectedData.Protect(key, null, DataProtectionScope.CurrentUser));
        return (key, false);
    }

    private static void Write(string file, byte[] bytes)
    {
        File.WriteAllBytes(file + ".new", bytes);
        File.Move(file + ".new", file, overwrite: true);
    }
}
