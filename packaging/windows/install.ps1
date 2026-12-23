# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# Installs or updates cbb on Windows 10 (1809 or later) or 11, in
# an administrator PowerShell, from the unpacked release archive:
#
#   powershell -ExecutionPolicy Bypass -File packaging\windows\install.ps1 [-Port N] [-HomeCgnat on|off] [-AutoUpdate on|off] [-Express | -NoFirewall]
#
# It installs cbb.exe and the windowless cbbw.exe to Program Files and adds
# them to PATH, with the tray app cbb-desktop.exe when the archive has it
# (started with every sign-in and now, in the Start menu as CBB), makes the cbb local group and adds the signed-in
# user to it, creates the cbb service, which runs as the virtual
# account NT SERVICE\cbb with only the privilege it needs, and the service
# cbb-hub, the server of a hub, as NT SERVICE\cbb-hub with ProgramData\cbb-hub,
# keeps its data in ProgramData\cbb where only the service and
# administrators may reach it, starts the agent with every sign-in and now,
# and registers the uninstaller under Settings, Apps. -Port moves the member
# port from 8764 to N, kept until the next -Port; -Port 8764 goes back.
# -HomeCgnat on (or CBB_HOME_CGNAT=1) counts 100.64.0.0/10, the carrier-grade
# NAT range, as the local network too, for a local network that uses it: the
# service, its firewall rules and its outbound limit; -HomeCgnat off goes
# back, and either is kept until the next one. It
# lists the rules of Windows Firewall that cbb needs (mDNS and
# the member port from the local network) and asks whether to add them; the
# answer is kept for later runs. -Express (CBB_FIREWALL=express) adds them
# without asking and says what it added, -NoFirewall (CBB_FIREWALL=no) adds
# none and prints the commands that would. While it manages them, every run
# removes the rules it added before and adds them again, so an old port
# stays closed. An outbound rule keeps the service on the local network
# until cbb global on lifts it, as the unit does on Linux; it is a limit,
# not an opening, so it is there whatever the answer. -AutoUpdate on|off (or
# CBB_AUTO_UPDATE) answers whether it updates itself once a day to a signed
# release, from a scheduled task as SYSTEM, which it asks otherwise and keeps
# (cbb update -auto); a copy from winget is left to winget. uninstall.ps1
# removes it all again.
#
# A failure prints what failed and the system's message; -Details (or
# CBB_ERROR_DETAILS=1) adds the full error record and where in the script
# it happened.
[CmdletBinding()]
param(
	[int]$Port = 0,
	[ValidateSet('', 'on', 'off')]
	[string]$HomeCgnat = '',
	[switch]$Express,
	[switch]$NoFirewall,
	[ValidateSet('', 'on', 'off')]
	[string]$AutoUpdate = '',
	[switch]$Details,
	[string]$Bin = ''
)

Set-StrictMode -Version 3
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

# The messages in the user's language (l10n.ps1, with the catalogs of
# packaging/l10n in the archive).
$catalogs = Join-Path $PSScriptRoot '..\l10n'
. (Join-Path $PSScriptRoot 'l10n.ps1') $catalogs

$name = 'cbb'
$hubName = 'cbb-hub'
$programDir = Join-Path $env:ProgramFiles $name
$dataDir = Join-Path ([Environment]::GetFolderPath('CommonApplicationData')) $name
$hubDir = Join-Path ([Environment]::GetFolderPath('CommonApplicationData')) $hubName
$serviceKey = "HKLM:\SYSTEM\CurrentControlSet\Services\$name"
$runKey = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Run'
$trayRun = "$name tray"
$shortcut = Join-Path ([Environment]::GetFolderPath('CommonPrograms')) 'CBB.lnk'
$uninstallKey = "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\$name"
$details = $Details -or $env:CBB_ERROR_DETAILS -eq '1'
$step = T 'starting'

trap {
	Write-Host (T 'install.ps1: %s failed: %s' $step ($_.Exception.Message)) -ForegroundColor Red
	if ($details) {
		$_ | Format-List * -Force | Out-String | Write-Host
		Write-Host $_.ScriptStackTrace
	} else {
		Write-Host (T 'Run it again with -Details for the full error.')
	}
	exit 1
}

# run runs a program and returns its exit code and output. Windows
# PowerShell 5.1 turns a program's error output into an error, which stops
# the script, so the error output is collected with errors allowed.
function run {
	param([string]$file, [string[]]$arguments)
	$ErrorActionPreference = 'Continue'
	$out = & $file @arguments 2>&1 | Out-String
	return [pscustomobject]@{ Code = $LASTEXITCODE; Out = $out.Trim() }
}

# exe runs a program and fails with its output when it fails.
function exe {
	param([string]$file, [string[]]$arguments)
	$r = run $file $arguments
	if ($r.Code -ne 0) {
		throw (T '%s %s exited with %s: %s' $file ($arguments -join ' ') ($r.Code) ($r.Out))
	}
	return $r.Out
}

$step = T 'checking for administrator rights'
$principal = New-Object Security.Principal.WindowsPrincipal([Security.Principal.WindowsIdentity]::GetCurrent())
if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
	Write-Host (T 'install.ps1: run it in a PowerShell opened with "Run as administrator".') -ForegroundColor Red
	exit 1
}
if ($Port -ne 0 -and ($Port -lt 1024 -or $Port -gt 65535)) {
	Write-Host (T 'install.ps1: -Port takes a port from 1024 to 65535.') -ForegroundColor Red
	exit 2
}
$firewall = 'ask'
if ($env:CBB_FIREWALL -in @('no', 'express')) {
	$firewall = $env:CBB_FIREWALL
}
if ($Express) {
	$firewall = 'express'
}
if ($NoFirewall) {
	$firewall = 'no'
}

$step = T 'checking the binaries'
if ($Bin -eq '') {
	$Bin = Join-Path $PSScriptRoot '..\..\cbb.exe'
}
$Bin = (Resolve-Path $Bin).Path
$binW = Join-Path (Split-Path $Bin) 'cbbw.exe'
if (-not (Test-Path $binW)) {
	throw (T 'cbbw.exe is missing beside %s' $Bin)
}
# The tray app; an archive without it installs the service and the agent.
$binTray = Join-Path (Split-Path $Bin) 'cbb-desktop.exe'
if (-not (Test-Path $binTray)) {
	$binTray = ''
}
# cbb-helper.exe, when the archive has it, goes beside cbb.exe, where cbb
# looks for it.
$binHelper = Join-Path (Split-Path $Bin) 'cbb-helper.exe'
if (-not (Test-Path $binHelper)) {
	$binHelper = ''
}
$version = (exe $Bin @('version')).Trim()
if ($version -notmatch 'windows/') {
	throw (T '%s is not built for Windows: %s' $Bin $version)
}

# The user signed in at the console, who gets the clipboard: the one who
# opened this window as administrator, or the one an administrator helped.
$step = T 'finding the signed-in user'
$user = (Get-CimInstance Win32_ComputerSystem).UserName
if (-not $user) {
	$user = [Security.Principal.WindowsIdentity]::GetCurrent().Name
}

$step = T 'stopping cbb'
foreach ($svc in @($name, $hubName)) {
	$service = Get-Service -Name $svc -ErrorAction SilentlyContinue
	if ($service -and $service.Status -ne 'Stopped') {
		Stop-Service -Name $svc -Force
	}
}
# The agents of every session and any cbb still running keep the files open.
# Stopping a process takes a moment, and an agent the last install started
# may still be starting, so each try stops what runs, waits for it to exit,
# and copies; a file still in use means another try.
# cbb update waits for this script in the cbb that the user or the timer
# started (CBB_UPDATE_PARENT), which is left running: its program is
# renamed aside instead, as Windows lets a running program be renamed but
# not overwritten.
$parent = 0
[void][int]::TryParse("$env:CBB_UPDATE_PARENT", [ref]$parent)
$stopRunning = {
	$running = @(Get-Process -Name cbbw, cbb, cbb-desktop, cbb-helper, cbb-forward, cbb-relay -ErrorAction SilentlyContinue | Where-Object {
		$_.Id -ne $parent -and $_.Path -and $_.Path.StartsWith("$programDir\", [StringComparison]::OrdinalIgnoreCase)
	})
	$running | Stop-Process -Force -ErrorAction SilentlyContinue
	$running | Wait-Process -Timeout 10 -ErrorAction SilentlyContinue
}

$step = T 'copying the files to %s' $programDir
New-Item -ItemType Directory -Force -Path $programDir | Out-Null
for ($try = 1; ; $try++) {
	& $stopRunning
	try {
		# The programs renamed aside before, those no longer running; a
		# rollback renames the new ones aside while the old one still runs.
		Get-ChildItem -Path $programDir -Filter 'cbb*.exe.*.old' -ErrorAction SilentlyContinue |
			Remove-Item -Force -ErrorAction SilentlyContinue
		if ($parent) {
			foreach ($f in @('cbb.exe', 'cbbw.exe', 'cbb-desktop.exe', 'cbb-helper.exe')) {
				$prog = Join-Path $programDir $f
				if (Test-Path $prog) {
					Move-Item $prog "$prog.$([DateTime]::UtcNow.Ticks).old"
				}
			}
		}
		Copy-Item -Force $Bin (Join-Path $programDir 'cbb.exe')
		Copy-Item -Force $binW (Join-Path $programDir 'cbbw.exe')
		if ($binTray) {
			Copy-Item -Force $binTray (Join-Path $programDir 'cbb-desktop.exe')
		}
		if ($binHelper) {
			Copy-Item -Force $binHelper (Join-Path $programDir 'cbb-helper.exe')
		}
		# Two servers that an install of 0.6 left there and nothing runs any more.
		foreach ($f in @('cbb-forward.exe', 'cbb-relay.exe')) {
			$old = Join-Path $programDir $f
			if (Test-Path $old) {
				Remove-Item -Force $old
			}
		}
		break
	} catch {
		if ($try -ge 10 -or $_.Exception -isnot [System.IO.IOException]) {
			throw
		}
		Start-Sleep -Milliseconds 500
	}
}
Copy-Item -Force (Join-Path $PSScriptRoot 'uninstall.ps1') (Join-Path $programDir 'uninstall.ps1')
# uninstall.ps1 speaks the user's language too.
Copy-Item -Force (Join-Path $PSScriptRoot 'l10n.ps1') (Join-Path $programDir 'l10n.ps1')
New-Item -ItemType Directory -Force (Join-Path $programDir 'l10n') | Out-Null
if (Test-Path $catalogs) {
	Copy-Item -Force (Join-Path $catalogs '*.tsv') (Join-Path $programDir 'l10n')
}
$cbb = Join-Path $programDir 'cbb.exe'
$cbbw = Join-Path $programDir 'cbbw.exe'
$tray = Join-Path $programDir 'cbb-desktop.exe'

$step = T 'adding cbb to PATH'
$path = [Environment]::GetEnvironmentVariable('Path', 'Machine')
if (($path -split ';') -notcontains $programDir) {
	[Environment]::SetEnvironmentVariable('Path', ($path.TrimEnd(';') + ';' + $programDir), 'Machine')
}

$step = T 'making the %s group' $name
$computer = [ADSI]"WinNT://$env:COMPUTERNAME,computer"
$exists = $false
foreach ($child in $computer.Children) {
	if ($child.SchemaClassName -eq 'Group' -and $child.Name -eq $name) {
		$exists = $true
	}
}
if (-not $exists) {
	$group = $computer.Create('group', $name)
	$group.Put('Description', 'May use the CBB service: cbb and the clipboard agent.')
	$group.SetInfo()
}
$step = T 'adding %s to the %s group' $user $name
$r = run net.exe @('localgroup', $name, $user, '/add')
# 1378: already a member.
if ($r.Code -ne 0 -and $r.Out -notmatch '1378') {
	throw (T 'net localgroup %s %s /add exited with %s: %s' $name $user ($r.Code) ($r.Out))
}

$step = T 'creating the service'
# makeService makes the service $svc, or sets right the one that is there, with
# a virtual account: an account of the service's own, with no password and
# no rights beyond what is granted to it here.
function makeService {
	param([string]$svc, [string]$path, [string]$title, [string]$description)
	if (-not (Get-Service -Name $svc -ErrorAction SilentlyContinue)) {
		New-Service -Name $svc -BinaryPathName $path -DisplayName $title -StartupType Automatic -Description $description | Out-Null
	}
	# The path and the display name through CIM, as Windows PowerShell 5.1 drops the quotes inside
	# an argument that it passes to sc.exe.
	$change = Get-CimInstance -ClassName Win32_Service -Filter "Name='$svc'" |
		Invoke-CimMethod -MethodName Change -Arguments @{ PathName = $path; DisplayName = $title }
	if ($change.ReturnValue -ne 0) {
		throw (T 'setting the service''s path failed with %s' ($change.ReturnValue))
	}
	exe sc.exe @('config', $svc, 'start=', 'auto', 'obj=', "NT SERVICE\$svc") | Out-Null
	exe sc.exe @('sidtype', $svc, 'unrestricted') | Out-Null
	exe sc.exe @('privs', $svc, 'SeChangeNotifyPrivilege') | Out-Null
	exe sc.exe @('failure', $svc, 'reset=', '86400', 'actions=', 'restart/5000/restart/5000/restart/60000') | Out-Null
	exe sc.exe @('failureflag', $svc, '1') | Out-Null
}
$hubSocket = Join-Path $hubDir 'run\hub.sock'
makeService -svc $name -path "`"$cbb`" service -hub-socket `"$hubSocket`"" -title 'CBB' `
	-description 'Shares the clipboard with the other devices on the local network.'
# The server of a hub, which strangers reach from the internet, as a service
# of its own: its account reads nothing of the service's. It answers that
# service only, and does nothing on a PC that is no hub.
$step = T 'creating the service of the hub''s server'
$hubPath = "`"$cbb`" hub-server -for `"NT SERVICE\$name`" -socket `"$hubSocket`" -dir `"$(Join-Path $hubDir 'data')`" -log `"$(Join-Path $hubDir 'logs\server.log')`""
makeService -svc $hubName -path $hubPath -title 'CBB hub server' -description 'Keeps the mailboxes of the group while this PC is a hub.'

# The settings: the ones given, else the ones kept from before, else the
# defaults (port 8764, 100.64.0.0/10 over the internet). The service
# reads CBB_PORT, CBB_HOME_CGNAT and CBB_INTERFACES from its environment,
# kept in its registry key.
$step = T 'setting the port'
$kept = (Get-ItemProperty -Path $serviceKey -Name Environment -ErrorAction SilentlyContinue)
$keptCgnat = $false
$keptPort = 8764
$keptInterfaces = $null
if ($kept) {
	foreach ($line in $kept.Environment) {
		if ($line -match '^CBB_PORT=(\d+)$') {
			$keptPort = [int]$Matches[1]
		}
		if ($line -eq 'CBB_HOME_CGNAT=1') {
			$keptCgnat = $true
		}
		# CBB_INTERFACES has no option: a value set by hand stays.
		if ($line -match '^CBB_INTERFACES=.') {
			$keptInterfaces = $line
		}
	}
}
if ($Port -eq 0) {
	$Port = $keptPort
}
if ($HomeCgnat -eq '' -and $env:CBB_HOME_CGNAT -in @('1', '0')) {
	$HomeCgnat = if ($env:CBB_HOME_CGNAT -eq '1') { 'on' } else { 'off' }
}
$cgnat = if ($HomeCgnat -eq '') { $keptCgnat } else { $HomeCgnat -eq 'on' }
$environment = @()
if ($Port -ne 8764) {
	$environment += "CBB_PORT=$Port"
}
if ($cgnat) {
	$environment += 'CBB_HOME_CGNAT=1'
	Write-Host (T '100.64.0.0/10 counts as the local network on this PC (-HomeCgnat on).')
}
if ($keptInterfaces) {
	$environment += $keptInterfaces
}
if ($environment.Count -eq 0) {
	Remove-ItemProperty -Path $serviceKey -Name Environment -ErrorAction SilentlyContinue
} else {
	New-ItemProperty -Path $serviceKey -Name Environment -PropertyType MultiString -Value $environment -Force | Out-Null
}

# sid is the SID of an account; the system and the administrators have
# full access to every folder below.
function sid {
	param([string]$account)
	return (New-Object Security.Principal.NTAccount $account).Translate([Security.Principal.SecurityIdentifier])
}

# narrowed is a protected access list: full access for the system, the
# administrators and $account.
function narrowed {
	param([string]$account)
	$acl = New-Object Security.AccessControl.DirectorySecurity
	$acl.SetAccessRuleProtection($true, $false)
	foreach ($who in @((New-Object Security.Principal.SecurityIdentifier 'S-1-5-18'), (New-Object Security.Principal.SecurityIdentifier 'S-1-5-32-544'), (sid $account))) {
		$acl.AddAccessRule((New-Object Security.AccessControl.FileSystemAccessRule($who, 'FullControl', 'ContainerInherit,ObjectInherit', 'None', 'Allow')))
	}
	$acl.SetOwner((New-Object Security.Principal.SecurityIdentifier 'S-1-5-32-544'))
	return $acl
}

# putFolder gives the folder $dir the access list $acl before anything is
# made in it: a new folder in the same call that makes it, one kept from
# before in a single call that replaces its owner and whole list.
function putFolder {
	param([string]$dir, [Security.AccessControl.DirectorySecurity]$acl)
	$folder = New-Object IO.DirectoryInfo $dir
	if (-not $folder.Exists) {
		if ($PSVersionTable.PSEdition -eq 'Core') {
			[IO.FileSystemAclExtensions]::Create($folder, $acl) | Out-Null
		} else {
			[IO.Directory]::CreateDirectory($dir, $acl) | Out-Null
		}
	} elseif ($PSVersionTable.PSEdition -eq 'Core') {
		[IO.FileSystemAclExtensions]::SetAccessControl($folder, $acl)
	} else {
		$folder.SetAccessControl($acl)
	}
}

# dataFolder makes the folder $dir of the account $account in ProgramData, or
# narrows the one that is there. ProgramData lets every user create folders,
# so a folder that was there before could belong to anyone: one that is a
# link, or that neither the administrators, the system nor this administrator
# owns, is moved aside without being entered, and the folder gets
# administrators as owner and a fresh, protected access list.
function dataFolder {
	param([string]$dir, [string]$account, [string[]]$folders)
	$script:step = T 'narrowing %s' $dir
	if (Test-Path -LiteralPath $dir) {
		$item = Get-Item -LiteralPath $dir -Force
		$owner = $null
		if (-not ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
			# Not Get-Acl: its module does not always load in the PowerShell
			# that runs this script.
			$acl = New-Object Security.AccessControl.DirectorySecurity -ArgumentList $dir, ([Security.AccessControl.AccessControlSections]::Owner)
			$owner = $acl.GetOwner([Security.Principal.SecurityIdentifier]).Value
		}
		$me = [Security.Principal.WindowsIdentity]::GetCurrent().User.Value
		if ($owner -notin @('S-1-5-32-544', 'S-1-5-18', $me)) {
			$aside = "$(Split-Path -Leaf $dir).untrusted-$([guid]::NewGuid().ToString('N'))"
			Rename-Item -LiteralPath $dir -NewName $aside
			Write-Warning (T '%s was not the administrators'' own; it is now %s' $dir $aside)
		}
	}
	# The folders in it then inherit that list from the start, so no user can
	# put a file in them while the lines below reset what is inside. run\ goes
	# with rmdir, which removes a junction the service account left there
	# without following it.
	putFolder $dir (narrowed $account)
	foreach ($f in $folders) {
		New-Item -ItemType Directory -Force -Path (Join-Path $dir $f) | Out-Null
	}
	if (Test-Path -LiteralPath (Join-Path $dir 'run')) {
		exe cmd.exe @('/d', '/c', 'rmdir', '/s', '/q', (Join-Path $dir 'run')) | Out-Null
	}
	# What is inside gets administrators as owner and the folder's list only.
	foreach ($inside in @(Get-ChildItem -LiteralPath $dir -Force)) {
		exe icacls.exe @($inside.FullName, '/setowner', '*S-1-5-32-544', '/T', '/C', '/L', '/Q') | Out-Null
		exe icacls.exe @($inside.FullName, '/reset', '/T', '/C', '/L', '/Q') | Out-Null
	}
}
# The service makes run\ itself, with the list that lets the group reach the
# control socket.
dataFolder -dir $dataDir -account "NT SERVICE\$name" -folders @('state', 'logs')
dataFolder -dir $hubDir -account "NT SERVICE\$hubName" -folders @('data', 'logs')
# The socket of the hub's server: Windows checks a client's right to write
# the socket file when it connects, and the file takes its access list from
# this folder, which adds the service, for the files in it only.
$acl = narrowed "NT SERVICE\$hubName"
$acl.AddAccessRule((New-Object Security.AccessControl.FileSystemAccessRule((sid "NT SERVICE\$name"), 'Read,Write', 'ObjectInherit', 'InheritOnly', 'Allow')))
putFolder (Join-Path $hubDir 'run') $acl

$step = T 'allowing cbb in Windows Firewall'
# Every rule carries the group cbb, so these lines and
# uninstall.ps1 remove exactly the rules added here. The outbound rule and
# the hub's port (cbb-hub) stay as cbb global left them, but for a port that
# a hub of 0.6 took its clients on, over UDP.
$ours = @(Get-NetFirewallRule -Group $name -ErrorAction SilentlyContinue | Where-Object { [string]$_.Direction -eq 'Inbound' -and
	($_.Name -ne "$name-hub" -or [string]($_ | Get-NetFirewallPortFilter).Protocol -ne 'TCP') })
$ours | Remove-NetFirewallRule
$on = @(Get-NetFirewallProfile | Where-Object { [string]$_.Enabled -eq 'True' } | ForEach-Object { $_.Name })
# With -HomeCgnat on, 100.64.0.0/10 is the local network too.
$from = @('LocalSubnet')
$fromText = T 'the local subnet'
$fromArg = 'LocalSubnet'
if ($cgnat) {
	$from += '100.64.0.0/10'
	$fromText = T 'the local subnet and 100.64.0.0/10'
	$fromArg = 'LocalSubnet, 100.64.0.0/10'
}
$fwOn = $on.Count -gt 0
# The answer is kept in the service's key, which uninstall.ps1 removes.
$answer = $firewall
$how = if ($answer -eq 'express') { T ' (express installation)' } else { '' }
if ($answer -eq 'ask') {
	$kept = Get-ItemProperty -Path $serviceKey -Name FirewallAnswer -ErrorAction SilentlyContinue
	$answer = if ($kept) { $kept.FirewallAnswer } else { '' }
	$how = T ' (as answered before)'
	# An installation from before the question added its rules without
	# one: they count as a Yes, kept from now on, so that an update never
	# removes rules without an answer.
	if (-not $kept -and $ours.Count -gt 0) {
		$answer = 'yes'
		$how = T ' (kept from an earlier installation)'
	}
}
# With the firewall off nothing needs saying: rules answered Yes before are
# kept current for the day it is turned on, and nothing is asked.
if ($fwOn -and $answer -notin @('yes', 'no', 'express')) {
	Write-Host (T 'Windows Firewall is on. The group''s devices reach CBB on TCP %s and find it over mDNS (UDP 5353), from %s only.' $Port $fromText)
	if ([Environment]::UserInteractive -and -not [Console]::IsInputRedirected) {
		$reply = Read-Host (T 'Let CBB allow them and keep these rules current? [y/N]')
		$how = ''
		$answer = if (Test-Yes $reply) { 'yes' } else { 'no' }
	} else {
		Write-Host (T 'No console to answer on; taken as No.')
	}
}
if ($answer -in @('yes', 'no', 'express')) {
	$keep = if ($answer -eq 'no') { 'no' } else { 'yes' }
	New-ItemProperty -Path $serviceKey -Name FirewallAnswer -PropertyType String -Value $keep -Force | Out-Null
}
$managed = $answer -in @('yes', 'express')
if ($managed) {
	New-NetFirewallRule -Group $name -DisplayName "CBB (TCP $Port)" -Direction Inbound -Action Allow `
		-Protocol TCP -LocalPort $Port -Program $cbb -RemoteAddress $from -Profile Any `
		-Description 'cbb members and phones on the local network connect here.' | Out-Null
	New-NetFirewallRule -Group $name -DisplayName 'CBB mDNS (UDP 5353)' -Direction Inbound -Action Allow `
		-Protocol UDP -LocalPort 5353 -Program $cbb -RemoteAddress $from -Profile Any `
		-Description 'cbb finds the other devices on the local network with mDNS.' | Out-Null
	if ($fwOn) {
		Write-Host (T 'Windows Firewall is on: CBB allowed the group''s devices through it%s and keeps these rules current.' $how)
	}
} elseif ($fwOn) {
	Write-Host (T 'Windows Firewall is on and blocks CBB, so the group''s devices cannot reach this computer. To allow them, run in an administrator PowerShell:')
	Write-Host "  New-NetFirewallRule -Group cbb -DisplayName 'CBB (TCP $Port)' -Direction Inbound -Action Allow -Protocol TCP -LocalPort $Port -Program '$cbb' -RemoteAddress $fromArg"
	Write-Host "  New-NetFirewallRule -Group cbb -DisplayName 'CBB mDNS (UDP 5353)' -Direction Inbound -Action Allow -Protocol UDP -LocalPort 5353 -Program '$cbb' -RemoteAddress $fromArg"
	Write-Host (T 'Or run the installer again with -Express ($env:CBB_FIREWALL = "express" for get.ps1), and CBB does it for you.')
}
if ($fwOn) {
	Write-Host (T 'CBB also adds an outbound rule that keeps its service on the local network and, with cbb global on, its group''s servers.')
}

$step = T 'keeping the service on the local network'
# The service may reach only the local network, as its systemd unit allows
# on Linux: a block rule beats every allow rule, so it holds whatever else
# the firewall allows. It is a limit, not an opening, so it is there
# whatever the answer above. Allowed are loopback, private IPv4,
# link-local, multicast and broadcast, and unique-local, link-local and
# multicast IPv6, and with -HomeCgnat on 100.64.0.0/10; the rule lists the
# rest. cbb global lets the service reach its group's hubs too
# (member/src/awaynet.rs, which keeps the same list), and a reinstall keeps
# what it allowed; while it allows nothing (no AwayAllow), every run writes
# the home-only rule again for the current setting.
$granted = Get-ItemProperty -Path $serviceKey -Name AwayAllow -ErrorAction SilentlyContinue
$rule = Get-NetFirewallRule -Name "$name-home-only" -ErrorAction SilentlyContinue
if (-not $rule -or -not $granted) {
	$middle = if ($cgnat) { @('11.0.0.0-100.63.255.255', '100.128.0.0-126.255.255.255') } else { @('11.0.0.0-126.255.255.255') }
	$outside = @('0.0.0.0-9.255.255.255') + $middle + @(
		'128.0.0.0-169.253.255.255',
		'169.255.0.0-172.15.255.255', '172.32.0.0-192.167.255.255', '192.169.0.0-223.255.255.255',
		'::2-fbff:ffff:ffff:ffff:ffff:ffff:ffff:ffff', 'fe00::-fe7f:ffff:ffff:ffff:ffff:ffff:ffff:ffff',
		'fec0::-feff:ffff:ffff:ffff:ffff:ffff:ffff:ffff')
	if ($rule) {
		$rule | Remove-NetFirewallRule
	}
	Remove-ItemProperty -Path $serviceKey -Name AwayAllow -ErrorAction SilentlyContinue
	New-NetFirewallRule -Name "$name-home-only" -Group $name -DisplayName 'CBB: only the local network' `
		-Direction Outbound -Action Block -Program $cbb -Service $name -RemoteAddress $outside -Profile Any `
		-Description 'The CBB service reaches only the local network and its group''s servers; cbb global changes this rule.' | Out-Null
}
# The server of a hub answers, and connects to nobody: Windows Firewall lets
# the answers to a connection out by itself.
Get-NetFirewallRule -Name "$hubName-closed" -ErrorAction SilentlyContinue | Remove-NetFirewallRule
New-NetFirewallRule -Name "$hubName-closed" -Group $name -DisplayName 'CBB hub server: connects to nobody' `
	-Direction Outbound -Action Block -Program $cbb -Service $hubName -Profile Any `
	-Description 'The server of a CBB hub only answers the devices that connect to it.' | Out-Null
# Whatever the rule allowed before (another -HomeCgnat), cbb global allow
# writes it for what the service asks for, once the service answers.

$step = T 'starting the service'
Start-Service -Name $hubName
Start-Service -Name $name

$step = T 'starting the agent with every sign-in'
New-ItemProperty -Path $runKey -Name $name -PropertyType String -Value "`"$cbbw`" agent" -Force | Out-Null

# The agent and the tray app must run as the user, not as administrator: a
# task that runs once in the user's session starts each now (one task per
# program, as a task runs its actions one after another and the agent does
# not return). Without a signed-in user, or if the task fails, the next
# sign-in starts them.
function startAsUser {
	param([string]$what, [string]$program, [string]$arguments)
	if ($what -eq 'agent') {
		$script:step = T 'starting the agent for %s' $user
	} else {
		$script:step = T 'starting the tray app for %s' $user
	}
	$task = "cbb $what start"
	try {
		if ($arguments) {
			$action = New-ScheduledTaskAction -Execute $program -Argument $arguments
		} else {
			$action = New-ScheduledTaskAction -Execute $program
		}
		$taskPrincipal = New-ScheduledTaskPrincipal -UserId $user -LogonType Interactive -RunLevel Limited
		$settings = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit ([TimeSpan]::Zero)
		Register-ScheduledTask -TaskName $task -Action $action -Principal $taskPrincipal -Settings $settings -Force | Out-Null
		Start-ScheduledTask -TaskName $task
		Start-Sleep -Seconds 1
	} catch {
		if ($what -eq 'agent') {
			Write-Host (T 'The agent did not start now (%s); it starts when %s signs in again.' ($_.Exception.Message) $user)
		} else {
			Write-Host (T 'The tray app did not start now (%s); it starts when %s signs in again.' ($_.Exception.Message) $user)
		}
		if ($details) {
			$_ | Format-List * -Force | Out-String | Write-Host
		}
	} finally {
		Unregister-ScheduledTask -TaskName $task -Confirm:$false -ErrorAction SilentlyContinue
	}
}
startAsUser -what 'agent' -program $cbbw -arguments 'agent'

if ($binTray) {
	$step = T 'starting the tray app with every sign-in'
	New-ItemProperty -Path $runKey -Name $trayRun -PropertyType String -Value "`"$tray`"" -Force | Out-Null
	$step = T 'adding CBB to the Start menu'
	$shell = New-Object -ComObject WScript.Shell
	$link = $shell.CreateShortcut($shortcut)
	$link.TargetPath = $tray
	$link.WorkingDirectory = $programDir
	$link.Description = 'One clipboard for the devices of your home'
	$link.Save()
	# Its window stays hidden until the tray item or the Start menu opens it.
	startAsUser -what 'tray app' -program $tray -arguments ''
}

$step = T 'registering the uninstaller'
New-Item -Force -Path $uninstallKey | Out-Null
$uninstall = "powershell.exe -NoProfile -ExecutionPolicy Bypass -File `"$(Join-Path $programDir 'uninstall.ps1')`""
$v = ($version -split ' ')[1]
foreach ($p in @(
		@('DisplayName', 'CBB', 'String'),
		@('DisplayVersion', $v, 'String'),
		@('Publisher', 'HunterEwok', 'String'),
		@('InstallLocation', $programDir, 'String'),
		@('DisplayIcon', $cbb, 'String'),
		@('UninstallString', $uninstall, 'String'),
		@('URLInfoAbout', 'https://github.com/HunterEwok/cbb', 'String'),
		@('NoModify', 1, 'DWord'),
		@('NoRepair', 1, 'DWord'))) {
	New-ItemProperty -Path $uninstallKey -Name $p[0] -Value $p[1] -PropertyType $p[2] -Force | Out-Null
}

$step = T 'waiting for the service'
$ok = $false
for ($i = 0; $i -lt 20; $i++) {
	& $cbb status *> $null
	if ($LASTEXITCODE -eq 0) {
		$ok = $true
		break
	}
	Start-Sleep -Milliseconds 500
}
if (-not $ok) {
	throw (T 'the service does not answer; its log is %s' (Join-Path $dataDir 'logs\service.log'))
}
$step = T 'writing the outbound rule for what the service reaches now'
& $cbb global allow
if ($LASTEXITCODE -ne 0) {
	throw (T 'cbb global allow exited with %s' $LASTEXITCODE)
}

# How this copy came, kept for cbb update: winget's own folder, else the
# installer's environment (CBB_INSTALL_METHOD), else get.ps1 or the zip,
# which cbb update replaces by itself.
$step = T 'recording how CBB was installed'
$method = if ($Bin -match '\\Microsoft\\WinGet\\') { 'winget' } elseif ($env:CBB_INSTALL_METHOD) { $env:CBB_INSTALL_METHOD } else { 'get' }
if ((run $cbb @('update', '-installed-by', $method)).Code -ne 0) {
	Write-Host (T 'Could not record how CBB was installed; cbb update takes it as get.ps1.')
}
# Automatic updates: as given, else as answered before, else asked. An
# update (CBB_UPDATING, set by cbb update) asks nothing and writes the kept
# task again.
if ($method -eq 'get') {
	$step = T 'setting automatic updates'
	$auto = if ($AutoUpdate) { $AutoUpdate } else { [string]$env:CBB_AUTO_UPDATE }
	if ($auto -notin @('on', 'off')) {
		$auto = (run $cbb @('update', '-auto')).Out
	}
	if ($auto -notin @('on', 'off') -and -not $env:CBB_UPDATING) {
		Write-Host (T 'CBB can check once a day for a release the project signed and install it; the check tells GitHub this device''s address, as any download does.')
		if ([Environment]::UserInteractive -and -not [Console]::IsInputRedirected) {
			$reply = Read-Host (T 'Update automatically? [y/N]')
			$auto = if (Test-Yes $reply) { 'on' } else { 'off' }
		} else {
			Write-Host (T 'Update automatically? [y/N] No console to answer on; not now. Later: cbb update -auto on')
		}
	}
	if ($auto -in @('on', 'off')) {
		$r = run $cbb @('update', '-auto', $auto)
		Write-Host $r.Out
		if ($r.Code -ne 0) {
			Write-Host (T 'Could not turn automatic updates %s; run cbb update -auto %s as administrator.' $auto $auto)
		}
	}
}

Write-Host (T 'CBB %s is running on TCP port %s; %s may use it.' $v $Port $user)
# An update of a device in a group keeps its group; joining one is the tray
# app's.
if (Test-Path (Join-Path $dataDir 'state\identity.json')) {
	Write-Host (T 'It stays in its group.')
}
Write-Host (T 'To remove it: Settings, Apps, CBB, Uninstall.')
