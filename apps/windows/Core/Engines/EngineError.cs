// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using Cbb.Api.V1;

namespace Cbb.Engines;

/// <summary>
/// An error that the engine answered, or that the app says in the engine's
/// form (docs/api.md, "Errors and logs"): the code for the app's own words,
/// the details for the log and for the person who shows them.
/// </summary>
public sealed class EngineError : Exception
{
    public EngineError(Error error) : base(error.Message) => Error = error.Clone();

    public EngineError(string code, Error.Types.Kind kind, string message, string details = "")
        : this(new Error { Code = code, Kind = kind, Message = message, Details = details })
    {
    }

    public Error Error { get; }

    public string Code => Error.Code;

    public Error.Types.Kind Kind => Error.Kind;

    public string Details => Error.Details;

    /// <summary>The code, the kind, the message and the details, for the log.</summary>
    public string Told => Tell(Error);

    public static string Tell(Error e)
    {
        string kind = e.Kind == Error.Types.Kind.Unspecified ? "" : $" ({e.Kind.ToString().ToUpperInvariant()})";
        string details = e.Details.Length == 0 ? "" : "\n" + e.Details;
        return $"{e.Code}{kind}: {e.Message}{details}";
    }
}

/// <summary>The person closed the system's question.</summary>
public sealed class CancelledByPerson : Exception
{
    public CancelledByPerson() : base("the person closed the system's question")
    {
    }
}

/// <summary>Why the service is out of reach.</summary>
public sealed class ServiceAway : Exception
{
    public ServiceAway(Reason why, string message, Exception? cause = null) : base(message, cause) => Why = why;

    public enum Reason
    {
        /// <summary>Nothing listens on the socket.</summary>
        NotRunning,

        /// <summary>This user may not open the socket.</summary>
        Denied,

        /// <summary>The connection broke, or what came does not read.</summary>
        Broken,
    }

    public Reason Why { get; }
}
