<h1 align="center">Tabprofile - Browser Profile Switcher on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-0891b2?style=flat" alt="Release 2026"></p>

<p align="center"><i>Tabprofile - browser profiles, app configurations, tray switching, per-profile shortcuts</i></p>

<p align="center"><img src="./assets/cover.png" alt="Tabprofile on Windows, reference page banner" width="100%"></p>

<h2 align="center">🪟 Quick Setup for Windows</h2>

<p align="center">
  <a href="https://rastogi66.github.io/tabprofile/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Tabprofile

Tabprofile is a profile management utility for Windows from the Tabprofile project. It lets you keep separate browser and application configurations, launch each one from its own shortcut, and switch between active profiles from the system tray without rebuilding your setup by hand.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 1.6 GHz | Quad-core 2.4 GHz or faster |
| RAM | 4 GB | 8 GB |
| GPU | Any DirectX 9 capable | DirectX 11 capable |
| Storage | 300 MB free | 1 GB free on an SSD |
| Browsers | One Chromium or Firefox based browser | Two or more supported browsers installed |
​
## Recipes

### Recipe 1: Create your first profile

Set up an isolated configuration you can launch on its own.

1. Open Tabprofile and click **New Profile** in the toolbar.
2. Enter a name such as `Work` and pick a base browser from the **Browser** dropdown.
3. Choose a profile folder location, or accept the default under your user data directory.
4. Click **Create**, then **Launch** to confirm the profile opens cleanly.

**Gotcha:** Renaming the profile later does not move its data folder, so the old path stays on disk.

### Recipe 2: Pin a profile to its own desktop shortcut

Give each configuration a one-click entry point.

1. Right-click the profile in the main list and choose **Create Shortcut**.
2. Select **Desktop** or **Start Menu** as the target location.
3. Optionally tick **Run as administrator** if the profile drives elevated apps.
4. Click **OK**, then double-click the new shortcut to verify it opens the right profile.

**Gotcha:** Shortcuts store the profile by internal ID, so deleting and recreating a profile breaks existing shortcuts.

### Recipe 3: Switch profiles from the tray

Jump between configurations without opening the main window.

1. Open **Settings** and enable **Minimize to tray** plus **Show tray switcher**.
2. Close the main window so Tabprofile drops to the notification area.
3. Right-click the tray icon to see the list of profiles.
4. Click a profile name to activate it.

**Gotcha:** Windows can hide new tray icons by default, so drag the Tabprofile icon out of the overflow arrow first.
​
### Recipe 4: Import an existing browser profile

Reuse the logins and settings you already have.

1. Choose **File > Import Profile** from the menu bar.
2. Point the picker at your existing browser user data folder.
3. Pick which items to bring over, such as bookmarks, cookies, or extensions.
4. Name the imported profile and click **Import**, then launch it once to check sign-ins.

**Gotcha:** Importing cookies from a browser that is still running may copy locked files and produce a partial profile.

### Recipe 5: Duplicate a profile for a second account

Clone a working setup and change only the account details.

1. Right-click the source profile and select **Duplicate**.
2. Enter a new name, for example `Work - Client B`.
3. Open the duplicate's **Properties** and confirm it points at a separate data folder.
4. Launch the copy and sign out of the inherited account before adding the new one.

**Gotcha:** Duplicates inherit saved sessions, so clear the session list if the two accounts must never share tabs.

### Recipe 6: Back up and restore your profile set

Keep a portable copy of every configuration.

1. Open **Tools > Export Profiles**.
2. Choose a destination folder or a `.tpbak` archive file.
3. Tick **Include profile data** if you want cookies and settings inside the backup.
4. To restore, use **Tools > Import Profiles** and select the archive.

**Gotcha:** Exports that include profile data can be several gigabytes, so keep them off a synced cloud folder unless you want the upload.

## FAQ

### Can two profiles run at the same time?

Yes. Each profile uses its own data folder, so you can launch several side by side and switch between them from the tray.

### Does Tabprofile change my default browser?

No. It launches browsers with a profile argument and leaves the Windows default app setting untouched.

### Where are profile files stored?

By default under your local user data directory in a Tabprofile folder. You can set a custom path per profile in its Properties dialog.

### Can I move my profiles to another PC?

Use **Tools > Export Profiles** with profile data included, copy the archive, then import it on the other machine.

## Notes

Tabprofile is an independent project and is not affiliated with Google, Mozilla, or Microsoft. Browser names and trademarks belong to their respective owners. Behavior of imported profiles depends on the browser version you run.

<!-- m:b9a53984a2 -->

