// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using Cbb.Api.V1;
using Cbb.Engines;
using Cbb.Look;
using Cbb.Model;
using Cbb.Screens;
using Cbb.Ui;
using Microsoft.UI.Xaml;
using static Cbb.Texts.Words;
using static Cbb.Views.Parts;
using Picture = Cbb.Ui.Picture;
using Step = Cbb.Api.V1.JoiningScreen.Types.Step;
using What = Cbb.Api.V1.Screen.Types.Wait.Types.What;

namespace Cbb.Views;

/// <summary>
/// A device joins: the screens AD and IN of the device that adds one, JN and
/// JI of the new one, by the steps of the shared logic.
/// </summary>
internal static class JoiningSheet
{
    public static Node Of(Ui ui, Sheet.Join sheet)
    {
        var screen = ui.Model.Screen(sheet.Screen) ?? new Screen { Name = sheet.Screen, Joining = new JoiningScreen() };
        return new Steps(ui, sheet, screen).Draw();
    }

    public static string Title(string screen) => screen switch
    {
        AD.Screen => T("Add a device"),
        IN.Screen => T("Send an invitation"),
        JI.Screen => T("Join with an invitation"),
        _ => T("Join a group"),
    };

    /// <summary>Eight digits in two groups.</summary>
    private static string Grouped(string digits) => digits.Length == 8 ? digits[..4] + " " + digits[4..] : digits;

    /// <summary>What the person typed, and the code that the camera read last.</summary>
    private sealed class Own
    {
        public string Typed { get; set; } = "";
        public SeenCode Seen { get; } = new();

        /// <summary>Why a file with an invitation does not read, and the screen it was so on.</summary>
        public (ulong Version, string Why)? Unread { get; set; }
    }

    private sealed class Steps(Ui ui, Sheet.Join sheet, Screen screen)
    {
        private readonly Own _own = ui.Of(sheet, () => new Own());
        private readonly JoiningScreen _at = screen.Joining;
        private readonly bool _adds = screen.Name == AD.Screen, _invites = screen.Name == IN.Screen, _byInvitation = screen.Name == JI.Screen;
        private Action? _enter;

        /// <summary>The field shows. Before a code is sent only a link may bring another.</summary>
        private bool Takes => _at.Step is Step.Take or Step.Show && !_invites && screen.Has(sheet.CodeButton);

        private string Scan => _adds ? AD.Scan : _byInvitation ? JI.Scan : JN.Scan;

        private string OwnCode => _adds ? AD.OwnCode : JN.OwnCode;

        public Node Draw()
        {
            string? again = ((string[])[AD.Again, IN.Again, JN.Again, JI.Again]).FirstOrDefault(screen.Has);
            string? problem = _own.Unread is { } unread && unread.Version == screen.Version ? unread.Why : ui.Model.ProblemOf(screen);
            List<Node?> kids =
            [
                .. _at.Step switch
                {
                    Step.Take => Take(),
                    Step.Show => _invites ? Invitation() : Code(),
                    Step.Invitation => Invited(),
                    Step.Send => [GoesToMain(), Button(AD.Send, T("Send the code"), accent: true)],
                    Step.Asks => Asks(),
                    Step.Fingerprint =>
                    [
                        Heading(T("Key fingerprint")), Compared(_at.Fingerprint),
                        Hint(T("Whoever invited you sees the same fingerprint on their device. Read it to them, so that they accept this device. Keep this screen open.")),
                    ],
                    _ => (Node?[])[],
                },
                problem is null ? null : Centred(Problem(screen.Name + ".problem", problem)!),
                screen.Wait is null ? null : Waits(screen.Name + ".wait", Waiting()),
                _at.Strange ? Network() : null,
                again is null ? null : Button(again, _invites ? T("New invitation") : T("Try again"), accent: true),
                Button(JN.NewDigits, T("Show new digits"), accent: true),
                .. Takes ? Field() : [],
            ];
            bool far = _adds && ui.Model.IsRoot && screen.Has(AD.Code);
            bool kept = _invites || _at.Admin || _at.Asks?.AcceptedBy is not null;
            return Sheets.Frame(ui, sheet, "joining", Title(screen.Name), 460, new Column { Gap = Large, Margin = new(0, 0, 2, 0), Kids = kids },
            [
                // For a device that cannot come near this one.
                far ? Cards.Link("AD.invite", T("Device far away? Send an invitation"), () => ui.Model.Join(IN.Screen)) : null,
                Space,
                // Where leaving takes nothing back, it is no cancel.
                Sheets.Close(ui, sheet, "joining.close", kept ? T("Close") : T("Cancel"), focus: !Takes),
            ], _enter);
        }

        // MARK: The steps

        /// <summary>The person gives a code: the camera, and the field under it.</summary>
        private Node?[] Take()
        {
            _own.Seen.Again();
            string hint = _byInvitation
                ? _at.Camera ? T("Point the camera at the invitation's QR code.") : T("Paste the invitation's text, or open its file.")
                : !_adds ? T("Add the device on the group's main device.")
                : _at.Camera ? T("Scan the code the new device shows: on it, choose Join a group.")
                : T("On the new device, choose Join a group, then type the digits that it shows.");
            return [_at.Camera ? KeySheets.Camera(ui, Read) : null, Hint(hint), _at.Admin ? GoesToMain() : null, .. Others()];
        }

        private void Read(string text)
        {
            if (ui.Model.Screen(sheet.Screen)?.Can(sheet.CodeButton) == true && _own.Seen.Takes(text))
            {
                Given(text);
            }
        }

        private void Given(string text)
        {
            _own.Unread = null;
            _ = ui.Model.Press(sheet.Screen, sheet.CodeButton, p => p.Code = text);
        }

        private Label GoesToMain() => Centred(new Label(T("The code goes to %@: confirm the device there.", _at.Main)) { Id = screen.Name + ".main" });

        /// <summary>The camera and this device's own code, where the other one shows.</summary>
        private Node?[] Others() => [Button(OwnCode, T("Show QR Code")), Button(Scan, T("Scan QR Code"))];

        /// <summary>This device's own code, and a new one's digits while they are of use.</summary>
        private Node?[] Code()
        {
            var code = _at.Code ?? new();
            double minutes = Math.Max(0, Math.Ceiling((Moment(code.ExpiresMs) - DateTimeOffset.Now).TotalMinutes));
            return
            [
                Picture(Drawn(code.Qr), T("QR code to join the group")),
                code.Digits.Length == 0 ? null : Centred(new Label(Grouped(code.Digits))
                {
                    Id = screen.Name + ".digits", Size = 34, Bold = true, Mono = true, Selects = true, Name = string.Join(' ', code.Digits.ToCharArray()),
                }),
                Hint(_adds ? T("On the new device, choose Join a group, then scan this code there. If it shows digits, type them here.")
                    : T("On the group's main device, choose Add a device, then scan this code or type these digits. Keep this screen open.")),
                code.ExpiresMs == 0 ? null : Centred(Dim(T("The code is valid for %lld more min.", (long)minutes), 12)),
                .. Others(),
            ];
        }

        /// <summary>The QR code of a text, made once for as long as the sheet shows it. The service gives the text alone.</summary>
        private IReadOnlyList<string> Drawn(string text)
        {
            var made = ui.Of(sheet, () => new Held<(string Text, IReadOnlyList<string> Rows)>(("", [])));
            if (made.Value.Text != text)
            {
                made.Value = (text, text.Length > 0 ? Qr.Make(text) : []);
            }
            return made.Value.Rows;
        }

        /// <summary>The invitation that this device sends.</summary>
        private Node?[] Invitation()
        {
            var code = _at.Code ?? new();
            return
            [
                Picture(Drawn(code.Invite), T("The invitation's QR code")),
                Hint(T("On the new device, open CBB, choose Join with an invitation and scan the code or paste its text. Show or send it only to the person who joins.")),
                code.ExpiresMs == 0 ? null : Hint(T("It works once, until %@, while this screen is open.", Clock(Moment(code.ExpiresMs)))),
                !_at.SecretPath ? null : Centred(new Label(T("The invitation holds the secret path of your group's own server too: whoever has it can use that server.")) { Id = "IN.secret" }),
                new Row
                {
                    Gap = Small, Across = HorizontalAlignment.Center,
                    Kids =
                    [
                        Push.Of("IN.share", T("Share the invitation"), () => _ = ui.Model.System.ShareInvitation(code.Invite)),
                        Push.Of("IN.copy", T("Copy"), () => ui.Model.System.CopyText(code.Invite)),
                    ],
                },
            ];
        }

        /// <summary>The person has an invitation in hand: nothing was sent yet.</summary>
        private Node?[] Invited() =>
        [
            new Picture(Shapes.Envelope, 44, Paint.Accent) { Across = HorizontalAlignment.Center },
            Heading(T("You are invited to a group")),
            Hint(T("Join only if you asked for this invitation. Whoever made it accepts this device once they have compared its fingerprint.")),
            Hint(T("The device syncs through the group's server, so sync over the internet is turned on here.")),
            Button(JI.Join, T("Join"), accent: true), Button(JI.Decline, T("Decline")),
        ];

        /// <summary>Who wants to join: what the admin and the device itself say stands over the buttons.</summary>
        private Node?[] Asks()
        {
            var asks = _at.Asks ?? new();
            string by = asks.AcceptedBy?.Shown() ?? "";
            return
            [
                Heading(_invites ? T("Accept %@?", asks.Name) : T("Add %@?", asks.Name)),
                by.Length == 0 ? null : Centred(new Label(T("Forwarded by %@", by)) { Id = "AD.by" }),
                Hint(Devices.Says(asks.Kind, asks.Key)),
                .. asks.Fingerprint.Length == 0 ? (Node?[])[]
                    : [Hint(T("It used the invitation. Accept it only if that device shows the same fingerprint:")), Compared(asks.Fingerprint)],
                !asks.ThenAlone ? null : Centred(new Label(T("The next devices from %@ come in without this question.", by)) { Id = "AD.alone" }),
                Button(IN.Accept, T("Accept"), accent: true), Button(IN.Decline, T("Decline")),
                Button(AD.Add, T("Add"), accent: true), Button(AD.Refuse, by.Length > 0 ? T("Don't add") : T("Cancel")),
            ];
        }

        /// <summary>New devices on a network of this computer do not find it; the person may trust that network.</summary>
        private Column Network() => new()
        {
            Id = "AD.strange", Gap = Small,
            Kids =
            [
                // As a failure, it says so already.
                _at.Step != Step.Show ? null : Centred(new Label(T("This computer is on a network that is none of the group's. New devices there cannot find it."))),
                Hint(T("If you trust this network, mark it as trusted.")),
                Button(AD.Trust, T("Trust this network")),
            ],
        };

        // MARK: The code of the other device

        private Node?[] Field()
        {
            string label = _adds ? T("The digits or the code of the new device") : _byInvitation ? T("Invitation text") : T("The code of the main device");
            bool can = screen.Can(sheet.CodeButton) && _own.Typed.Trim().Length > 0;
            void Gives()
            {
                if (screen.Can(sheet.CodeButton) && _own.Typed.Trim().Length > 0)
                {
                    string text = _own.Typed;
                    _own.Typed = "";
                    Given(text);
                }
            }
            _enter = Gives;
            var give = Wide(Push.Of(sheet.CodeButton, _adds ? T("Add") : _byInvitation ? T("Continue") : T("Join"), Gives, Cbb.Ui.Look.Accent));
            give.Enabled = can;
            var file = Wide(Push.Of("JI.file", T("Open a file"), () => _ = OpenFile()));
            file.Enabled = screen.Can(sheet.CodeButton);
            return
            [
                new Column
                {
                    Key = "field", Gap = Medium,
                    Kids =
                    [
                        Hint(label),
                        new Field(_own.Typed, text => _own.Typed = text)
                        {
                            Id = screen.Name + ".field", Name = label, Mono = true, Focus = true, Enters = Gives,
                            Hollow = _byInvitation ? "cbb://join#…" : _adds ? "cbb://joiner?…" : "cbb://pair?…",
                        },
                        give, _byInvitation ? file : null,
                    ],
                },
            ];
        }

        private async Task OpenFile()
        {
            try
            {
                if (await ui.Model.System.PickInvitation() is { } file)
                {
                    Given(await AppModel.ReadInvitation(file));
                }
            }
            catch (Exception e)
            {
                _own.Unread = (screen.Version, ui.Model.Tell.Error(e));
                Tree.Touch();
            }
        }

        // MARK: Parts

        private string Waiting() => screen.Waits() switch
        {
            What.Moment when _invites && _at.Step == Step.Waits => T("Opening the invitation on the group's server…"),
            What.Looks => T("Looking for the device…"),
            What.Adds => T("Waiting for %@…", _at.Name),
            What.Server => T("Connecting to the group's server…"),
            What.MainAway => T("Open CBB on %@.", _at.Main),
            What.MainLooks => T("%@ is looking for the new device…", _at.Main),
            What.MainAsks => _at.Admin && _at.Name.Length > 0 ? T("Confirm %@ on %@.", _at.Name, _at.Main) : T("Confirm on the main device."),
            var what => Parts.Waiting(what),
        };

        private Push? Button(string name, string text, bool accent = false)
        {
            void Presses()
            {
                // The person goes on: the camera may read the same code again.
                _own.Seen.Forget();
                _ = ui.Model.Press(screen.Name, name);
            }
            if (Press(ui, screen, name, text, accent ? Cbb.Ui.Look.Accent : Cbb.Ui.Look.Normal, Presses) is not { } push)
            {
                return null;
            }
            push.Key = name;
            if (accent && !Takes && screen.Can(name))
            {
                _enter = Presses;
            }
            return Wide(push);
        }

        private static Push Wide(Push push)
        {
            push.Across = HorizontalAlignment.Stretch;
            return push;
        }

        private static Label Centred(Label label)
        {
            label.Align = TextAlignment.Center;
            return label;
        }

        private static Label Heading(string text) => Centred(new Label(text) { Size = 20, Bold = true });

        private static Label Hint(string text) => Centred(Dim(text));

        /// <summary>A fingerprint of a key, which two people compare.</summary>
        private Label Compared(string fingerprint) =>
            Centred(new Label(fingerprint) { Id = screen.Name + ".fingerprint", Mono = true, Bold = true, Size = 18, Selects = true });

        private QrPicture? Picture(IReadOnlyList<string> rows, string name) => rows.Count == 0 ? null
            : new QrPicture(rows) { Id = screen.Name + ".qr", Name = name, Width = 260, Height = 260, Across = HorizontalAlignment.Center };
    }
}
