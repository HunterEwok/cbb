# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# Checks who may connect to the hub's server that install.ps1 set up
# (docs/mailbox-hub.md): the access list of the socket file itself, by which
# Windows decides, and that it refuses a user of the computer.
#
#   pwsh -File .github/hubsocket.ps1 SOCKET
param([Parameter(Mandatory)][string]$path)
$ErrorActionPreference = 'Stop'

# The socket is a reparse point that no other call opens, .NET's own neither.
Add-Type -TypeDefinition @'
using System;
using System.ComponentModel;
using System.Runtime.InteropServices;
using Microsoft.Win32.SafeHandles;
public static class SocketFile {
	[DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
	static extern SafeFileHandle CreateFileW(string name, uint access, uint share, IntPtr security, uint how, uint flags, IntPtr template);
	[DllImport("advapi32.dll", SetLastError = true)]
	static extern bool GetKernelObjectSecurity(SafeFileHandle h, uint what, byte[] into, uint size, out uint needed);
	public static byte[] Security(string path) {
		const uint ReadControl = 0x20000, ShareAll = 7, OpenExisting = 3, OpenReparsePoint = 0x200000, Dacl = 4;
		using (var h = CreateFileW(path, ReadControl, ShareAll, IntPtr.Zero, OpenExisting, OpenReparsePoint, IntPtr.Zero)) {
			if (h.IsInvalid) throw new Win32Exception();
			uint size;
			GetKernelObjectSecurity(h, Dacl, null, 0, out size);
			var b = new byte[size];
			if (!GetKernelObjectSecurity(h, Dacl, b, size, out size)) throw new Win32Exception();
			return b;
		}
	}
}
'@
$list = (New-Object Security.AccessControl.RawSecurityDescriptor -ArgumentList ([SocketFile]::Security($path)), 0).DiscretionaryAcl
if ($null -eq $list) { throw "$path has no access list: everybody may connect" }
$who = @{}
foreach ($entry in $list) {
	if ($entry.AceType -ne 'AccessAllowed') { throw "$path has an entry of the kind $($entry.AceType)" }
	$name = $entry.SecurityIdentifier.Translate([Security.Principal.NTAccount]).Value
	$who[$name] = $who[$name] -bor $entry.AccessMask
}
$names = @($who.Keys | Sort-Object) -join ', '
Write-Host "$path lets in $names"
if ($names -ne 'BUILTIN\Administrators, NT AUTHORITY\SYSTEM, NT SERVICE\cbb, NT SERVICE\cbb-hub') { throw "$path lets in $names" }
# The service reads and writes there; the list and the file are not its own.
$own = [int][Security.AccessControl.FileSystemRights]'Delete, ChangePermissions, TakeOwnership'
if ($who['NT SERVICE\cbb'] -band $own) { throw ('the service may do 0x{0:x} with {1}' -f $who['NT SERVICE\cbb'], $path) }

$user = 'cbb-stranger'
$password = New-Object Security.SecureString
"$([guid]::NewGuid())aA1!".ToCharArray() | ForEach-Object { $password.AppendChar($_) }
New-LocalUser -Name $user -Password $password | Out-Null
try {
	$connect = @"
try {
	`$s = [Net.Sockets.Socket]::new('Unix', 'Stream', 'Unspecified')
	`$s.Connect([Net.Sockets.UnixDomainSocketEndPoint]::new('$path'))
	'connected'
} catch { `$_.Exception.GetBaseException().SocketErrorCode; [Console]::Error.WriteLine(`$_) }
"@
	$start = New-Object Diagnostics.ProcessStartInfo -Property @{
		FileName = (Get-Process -Id $PID).Path
		Arguments = '-NoProfile -NonInteractive -EncodedCommand ' + [Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($connect))
		WorkingDirectory = $env:SystemRoot
		UserName = $user
		Domain = $env:COMPUTERNAME
		Password = $password
		UseShellExecute = $false
		RedirectStandardOutput = $true
	}
	$p = [Diagnostics.Process]::Start($start)
	$said = $p.StandardOutput.ReadToEnd().Trim()
	$p.WaitForExit()
	if ($said -ne 'AccessDenied') { throw "a user of the computer at ${path}: '$said', exit code $($p.ExitCode)" }
	Write-Host "a user of the computer is refused: $said"
} finally {
	Remove-LocalUser -Name $user
}
