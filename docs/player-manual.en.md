<!-- languages -->
[日本語](player-manual.md) | **English** | [Español](player-manual.es.md) | [简体中文](player-manual.zh-Hans.md) | [繁體中文](player-manual.zh-Hant.md) | [العربية](player-manual.ar.md) | [हिन्दी](player-manual.hi.md) | [한국어](player-manual.ko.md) | [Français](player-manual.fr.md) | [Português (Brasil)](player-manual.pt-BR.md)

# How to use the game launcher

> Translated from [the Japanese original](player-manual.md). This is a draft translation that has not been reviewed by a native speaker. If something is wrong, the Japanese original takes precedence.

This page is common to every circle's launcher.

The launcher is an app that starts your games and fetches updates for them. It is made for each circle (creator), and shows that circle's games.
For how to play a game itself, see the guide inside each game.

## Opening it

- **mac**: Open the distributed dmg, drag the launcher into "Applications", and start it.
  The first time, you will see "... was not opened" (because the app has not been notarized by Apple).
  Open "System Settings" → "Privacy & Security" and press "Open Anyway" near the bottom.
  It will not appear from the second time on.
- **Windows**: Extract the distributed zip, keep the two files inside (`xxx.exe` and `xxx.shelf-config.json`) **in the same folder**, and double-click the exe.
  Do not run it directly from inside the zip (it cannot read the settings file and will not start). If you rename the exe, rename the settings file to the same name.

Updating the launcher itself: if the circle has set it up, the launcher checks for a newer version of itself every time it starts, updates automatically, and restarts.
If it fails, the reason is shown on screen (you can keep using the launcher).

You can change the display language with "Language" at the top. By default it follows your OS language.

## Reading the screen

When it starts, the circle's games appear as cards. Games that are already installed come first, and the others are below.
"Check for updates" at the top fetches the latest information again.
When it cannot connect, it shows the information from last time. If "Check for updates" or "Retry" fails, the reason is shown.

At the top of each card is a version. "1.2.0 → 1.3.0" means "your version → the latest version", "v1.3.0" is your version, and "Latest: 1.3.0" is the distributed version.

The status below the description means the following.

| Display | Meaning | What you can do |
|---|---|---|
| ✓ Up to date | The latest version is installed | "Launch" |
| Update available | A newer version exists | "Update", "Launch" |
| Update available (migration) | There is an update that switches you to the version for your environment (CPU type) | "Update", "Launch" |
| No update for this OS | There is no newer version for your OS yet | "Launch" |
| Confirmation needed | It is installed, but it could not be verified automatically as a genuine version | "Launch" / "Select the original installer" (below) / open the store page / "Learn more" |
| Cannot verify the full version | A version that cannot be confirmed as the full version, such as a trial, is installed | open the store page / "Learn more" (this page) / "Launch" |
| Event distribution only | The game is distributed only at events | – |
| Cannot verify | The latest information could not be obtained | "Retry" (and "Launch" if installed) |
| No distribution information | The latest information does not list this game | "Launch" if installed |
| (nothing) | Not installed yet | Open the distribution site |

## Updating

1. Press "Update". The download progress appears on the card. To stop, press "Cancel".
2. The downloaded file is checked against the value recorded by the distributor before it is used. If they do not match, it is not run.
3. When it installs automatically, you are done. If it cannot, the downloaded file is opened. Follow the instructions that appear.

On Windows, if the installer does not appear, or "Access denied" appears, security software may have blocked it.
With Avast, add the download folder `%LOCALAPPDATA%\com.famibee.appshelf\downloads` under "Settings" → "General" → "Exceptions", and press "Update" again.
When you add the folder, a red screen may warn "This exception is too broad". Do not be alarmed; the warning appears because you are specifying a whole folder instead of a file.
Make sure the folder name is the same as above before you continue.
Folders in the exceptions are not scanned, so remove it from the exceptions once the update is finished.
Registering an exception is at your own judgment and responsibility. The author of the launcher generator is not liable for any damage caused by registering an exception or by using the launcher.

When several games can be updated, "Update N games" at the top updates them one after another.
If you press "Update" on another game during an update, it shows "Waiting…" and starts after the previous one finishes. You can also "Cancel" while waiting.

If "Download failed" appears, the cause is on the distributor's side (for example, the file is not there) or a network problem.
Wait a while and press "Update" again. If it continues, please contact them through "Report a problem" at the bottom of the screen.

## When it says "Confirmation needed"

This appears when the app cannot automatically confirm from its contents that it is a genuine version, for example an older version.
Press "Select the original installer" and choose the installer you used when you bought it (.dmg on mac, .exe on Windows).
If it matches a past genuine version, you will see "Verified. Update to the latest version?". Press "Update" to download and install the latest version.
If the latest version information could not be obtained, or there is no distribution for your OS, that is shown.
If it does not match, use the store button or "Learn more".

The result is not saved. If you press "Cancel", select the installer again.

## When it says "Cannot verify the full version"

A version that cannot be confirmed as the full version, such as a trial, is installed. Get the full version from the store button.

## If you need help

At the bottom of the screen are the circle's official site, the place to report problems, and their contact information. Please send questions about the games and their distribution there.
