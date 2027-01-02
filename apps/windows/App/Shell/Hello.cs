// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Runtime.InteropServices.WindowsRuntime;
using System.Security.Cryptography;
using System.Security.Principal;
using Cbb.Api.V1;
using Cbb.Engines;
using Cbb.Model;
using Windows.Security.Credentials;
using Windows.Security.Cryptography.Core;
using static Cbb.Texts.Words;

namespace Cbb.Shell;

/// <summary>
/// Windows Hello. A key of it signs only once the person showed their face or
/// finger, or typed the PIN of this computer.
/// </summary>
internal static class Hello
{
    /// <summary>The key that the service knows this user by, the same as of cbb in a terminal.</summary>
    private const string AdminKey = "tools.cbb.admin";

    public static Task<bool> IsSetUp() => KeyCredentialManager.IsSupportedAsync().AsTask();

    /// <summary>Makes a key, in place of one with this name.</summary>
    public static async Task<KeyCredential> Make(string name)
    {
        if (!await IsSetUp().ConfigureAwait(false))
        {
            throw new SaidError(T("Set up Windows Hello first: in the Settings of Windows, Accounts, Sign-in options."), "KeyCredentialManager is not supported");
        }
        var made = await KeyCredentialManager.RequestCreateAsync(name, KeyCredentialCreationOption.ReplaceExisting);
        return Is(made.Status) ? made.Credential : throw new KeyNotFoundException("Windows Hello made no key");
    }

    /// <summary>Signs with the key; <see cref="KeyNotFoundException"/> when there is none of this name.</summary>
    public static async Task<byte[]> Sign(string name, byte[] message)
    {
        var opened = await KeyCredentialManager.OpenAsync(name);
        if (!Is(opened.Status))
        {
            throw new KeyNotFoundException("Windows Hello has no key " + name);
        }
        var signed = await opened.Credential.RequestSignAsync(message.AsBuffer());
        return Is(signed.Status) ? signed.Result.ToArray() : throw new KeyNotFoundException("Windows Hello has no key " + name);
    }

    public static async Task Forget(string name)
    {
        try
        {
            await KeyCredentialManager.DeleteAsync(name);
        }
        catch (Exception e) when (e.HResult == unchecked((int)0x80090011))
        {
            // NTE_NOT_FOUND: it is gone already.
        }
    }

    /// <summary>False when there is no such key. What the person closed, and an error, throw.</summary>
    private static bool Is(KeyCredentialStatus status) => status switch
    {
        KeyCredentialStatus.Success => true,
        KeyCredentialStatus.NotFound => false,
        KeyCredentialStatus.UserCanceled or KeyCredentialStatus.UserPrefersPassword => throw new CancelledByPerson(),
        _ => throw new SaidError(T("Windows did not confirm it."), "Windows Hello: " + status),
    };

    /// <summary>The person confirms at this computer, with no key behind it.</summary>
    public static async Task Ask(nint window, string why)
    {
        var said = await Windows.Security.Credentials.UI.UserConsentVerifierInterop.RequestVerificationForWindowAsync(window, why);
        switch (said)
        {
            case Windows.Security.Credentials.UI.UserConsentVerificationResult.Verified:
                return;
            case Windows.Security.Credentials.UI.UserConsentVerificationResult.Canceled:
                throw new CancelledByPerson();
            case Windows.Security.Credentials.UI.UserConsentVerificationResult.DeviceNotPresent or Windows.Security.Credentials.UI.UserConsentVerificationResult.NotConfiguredForUser:
                throw new SaidError(T("Set up Windows Hello first: in the Settings of Windows, Accounts, Sign-in options."), said.ToString());
            default:
                throw new SaidError(T("Windows did not confirm it."), "UserConsentVerifier: " + said);
        }
    }

    /// <summary>The confirmations that the service asks for (docs/api.md, "The engine in the service").</summary>
    public sealed class ForService(Func<bool> details) : IConfirm
    {
        public async Task<string?> Answer(HostAdminConfirmResult how)
        {
            switch (how.Answer)
            {
                case "sign":
                    try
                    {
                        byte[] signature = await Sign(AdminKey, how.Message.ToByteArray()).ConfigureAwait(false);
                        return Convert.ToBase64String(how.Challenge.Span) + "." + Convert.ToBase64String(signature);
                    }
                    catch (KeyNotFoundException)
                    {
                        // The person set Windows Hello up anew since.
                        await Register().ConfigureAwait(false);
                        return null;
                    }
                case "register":
                    await Register().ConfigureAwait(false);
                    return null;
                default:
                    throw new EngineError("host/confirm", Error.Types.Kind.Unavailable, "The service asks for another way to confirm.", how.Answer);
            }
        }

        /// <summary>Makes the key, which the administrator lets the service know.</summary>
        private async Task Register()
        {
            var key = await Make(AdminKey).ConfigureAwait(false);
            byte[] open = key.RetrievePublicKey(CryptographicPublicKeyBlobType.Pkcs1RsaPublicKey).ToArray();
            using var me = WindowsIdentity.GetCurrent();
            await Elevated.Run(details(), "confirm-key", me.User!.Value, Convert.ToBase64String(open)).ConfigureAwait(false);
        }
    }
}

/// <summary>
/// Seals the keys of the group's owner with a signature of Windows Hello,
/// which is the same for the same bytes: only the person at this computer
/// gets it again (docs/bus-owner.md).
/// </summary>
internal sealed class OwnerSeal(Cbb.Local.AppSettings settings)
{
    private const int Salt = 32, Nonce = 12, Tag = 16, Name = 8;
    private static readonly byte[] s_purpose = "cbb group owner keys v1\n"u8.ToArray();
    private static readonly TimeSpan s_kept = TimeSpan.FromSeconds(30);
    private readonly Lock _lock = new();
    private byte[] _key = [], _of = [];

    /// <summary>The bytes: the name of the key, the salt, the nonce, the tag, and what is sealed.</summary>
    public byte[] Seal(ReadOnlySpan<byte> keys)
    {
        byte[] head = RandomNumberGenerator.GetBytes(Name + Salt + Nonce);
        string name = NameOf(head);
        // It is noted before it is made: one that served nothing goes with the group.
        settings.OwnerKeys = [.. settings.OwnerKeys, name];
        Hello.Make(name).GetAwaiter().GetResult();
        byte[] output = new byte[head.Length + Tag + keys.Length];
        head.CopyTo(output, 0);
        using var aes = new AesGcm(KeyOf(head), Tag);
        aes.Encrypt(head.AsSpan(Name + Salt, Nonce), keys, output.AsSpan(head.Length + Tag), output.AsSpan(head.Length, Tag), head);
        return output;
    }

    public byte[] Open(ReadOnlySpan<byte> sealed_)
    {
        const int start = Name + Salt + Nonce;
        if (sealed_.Length <= start + Tag)
        {
            throw new InvalidDataException("the sealed keys of the owner are too short");
        }
        byte[] head = sealed_[..start].ToArray();
        byte[] output = new byte[sealed_.Length - start - Tag];
        using var aes = new AesGcm(KeyOf(head), Tag);
        try
        {
            aes.Decrypt(head.AsSpan(Name + Salt, Nonce), sealed_[(start + Tag)..], sealed_.Slice(start, Tag), output, head);
        }
        catch (AuthenticationTagMismatchException e)
        {
            throw new KeyNotFoundException("the key of Windows Hello is another one", e);
        }
        return output;
    }

    /// <summary>No group is here any more.</summary>
    public async Task Forget()
    {
        Wipe();
        foreach (string name in settings.OwnerKeys)
        {
            await Hello.Forget(name).ConfigureAwait(false);
        }
        settings.OwnerKeys = [];
    }

    private static string NameOf(byte[] head) => "tools.cbb.owner." + Convert.ToHexStringLower(head.AsSpan(0, Name));

    /// <summary>The key of these bytes. One yes of the person holds 30 seconds for the same: the engine opens at once what it sealed, to check it.</summary>
    private byte[] KeyOf(byte[] head)
    {
        byte[] of = head[..(Name + Salt)];
        lock (_lock)
        {
            if (_key.Length > 0 && of.AsSpan().SequenceEqual(_of))
            {
                return _key;
            }
        }
        byte[] signature = Hello.Sign(NameOf(head), [.. s_purpose, .. of.AsSpan(Name)]).GetAwaiter().GetResult();
        byte[] key = HKDF.DeriveKey(HashAlgorithmName.SHA256, signature, 32, of[Name..], s_purpose);
        CryptographicOperations.ZeroMemory(signature);
        lock (_lock)
        {
            (_key, _of) = (key, of);
        }
        _ = Task.Delay(s_kept).ContinueWith(_ => Wipe(key), TaskScheduler.Default);
        return key;
    }

    /// <param name="key">Only while this one is kept; null for any.</param>
    private void Wipe(byte[]? key = null)
    {
        lock (_lock)
        {
            if (key is null || ReferenceEquals(key, _key))
            {
                // Not zeroed: a call may still use it.
                (_key, _of) = ([], []);
            }
        }
    }
}
