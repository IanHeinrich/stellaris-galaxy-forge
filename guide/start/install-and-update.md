---
title: Install and update
description: Download Galaxy Forge, get past the install warnings, open it again later and keep it up to date.
aliases: [download, installer, setup, exe, msi, windows defender, defender, smartscreen, unknown publisher, run anyway, virus, gatekeeper, xattr, linux, mac, macos, appimage, deb, rpm, open again, start menu, launch, new version, check for updates, checksum, sha256]
---
# Install and update

Galaxy Forge is a desktop app for Windows, macOS and Linux. It runs
outside the game. I use it on Windows, and the Mac and Linux builds have
had less use.

<p class="download">
  <VPButton tag="a" size="big" theme="brand" text="Download the latest release" href="https://github.com/IanHeinrich/stellaris-galaxy-forge/releases/latest" />
</p>

## Install on Windows

Download `Stellaris-Galaxy-Forge-<version>-Windows-Installer.exe` and run
it.

To run it without installing, download
`Stellaris-Galaxy-Forge-<version>-Windows-No-Install.zip` instead. Unzip
it and run the app inside. For managed installs there is also an MSI.

## Get past the Windows warning

If Windows SmartScreen shows a warning, click More info, then Run anyway.
It warns because the signing certificate is new. The installer is signed
by "Open Source Developer, Ian Heinrich".

If your browser says the file isn't commonly downloaded, choose Keep.

If your antivirus reports the file as malware, check the file against
`SHA256SUMS` on the Releases page. It lists a checksum for every file. If
the checksum matches, [report it](../reference/troubleshooting.md#report-a-bug)
with the name of the detection.

## Install on a Mac

Download `Stellaris-Galaxy-Forge-<version>-Mac.dmg`. It runs on Intel and
Apple silicon Macs.

1. Open the `.dmg` and move Stellaris Galaxy Forge into Applications.
2. The app isn't signed, so Gatekeeper refuses to open it at first. Open
   Terminal and run
   `xattr -cr "/Applications/Stellaris Galaxy Forge.app"`, or
   right-click the app in Applications and choose Open.
3. Open the app from Applications.

## Install on Linux

Download `Stellaris-Galaxy-Forge-<version>-Linux.AppImage`. In a
terminal, make it executable and start it. Change `~/Downloads` if you
saved it somewhere else:

```sh
cd ~/Downloads
chmod +x Stellaris-Galaxy-Forge-*-Linux.AppImage
./Stellaris-Galaxy-Forge-*-Linux.AppImage
```

If the folder holds more than one version, use the full file name in
place of the `*`.

There are also `Linux-Debian-Ubuntu.deb` and `Linux-Fedora.rpm` packages.
All three are built on Ubuntu 22.04 for x86_64.

## Open it again

Open Galaxy Forge from the Start menu on Windows, or from Applications on
a Mac. Stellaris and its launcher don't start it.

It isn't a mod. Subscribing to its
[Workshop page](https://steamcommunity.com/sharedfiles/filedetails/?id=3805578137)
installs nothing. Most scenarios are played through the
[Paint a Galaxy](../scenario/paint-a-galaxy.md) mod.

## Update the app

When the app starts, it checks for a new release and shows a badge if
there is one. Click the badge to read the release notes of every version
since yours, then choose "Install and restart".
The link under the notes opens the app's Workshop page, where you can
rate it.

The no-install zip and the `.deb` and `.rpm` packages can't install the
update. Choose "Open releases page" and download the new version.

To check by hand, choose "Check for updates…" in the Help menu. "Check
for updates at start" in the same menu turns the check at start on or
off.

The same setting lets Galaxy Forge download a short list of edits known
to be broken. It does this at start, about once an hour, and when
Stellaris updates while the app is open. An edit on the list can be
turned off until it is fixed. Nothing about you or your save is sent.
