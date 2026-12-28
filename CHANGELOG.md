# Changelog

The release workflow takes the notes of a release from the section with
its version. The heading line of each section is exactly `## <version>`.

## 0.2.1

- New settings window. The Status page shows your displays on a stage: the
  curtain opens when a stream starts, and the displays that are off go
  dark. The title says if you can stream. Only checks that are not OK
  show, most with what to do.
- Three pages instead of five: Status, Settings and About. Driver repair
  and **Restore displays** are now on the Status page, the watcher
  switches on the Settings page, and the log folder on the About page.
- Settings are saved at once, without a Save button.
- New names for some settings: **Turn other displays off during a
  stream** is now a choice between **Turn my displays off** and **Keep my
  displays on**, **Guard time** is **Repeat for**, and **Guard repeats**
  is **Repeat at most**.
- **Start with Windows** (was **Start at logon**) also turns the start on
  again when it is off in Windows Settings > Apps > Startup.
- After a stream, urakata no longer applies the layout three times when a
  saved display is unplugged.
- If your displays cannot be turned on again after a stream, for example
  because Windows is locked, urakata tries again later. Before, it gave up
  after three tries until the watcher started again.
- New logo colours. For the new artwork of an existing Steam entry, exit
  Steam and run `urakata steam-entry --add` again. The setup guide has
  the full command.

## 0.1.3

- The About page of the settings window can now install an update: after
  **Look for updates**, press **Install**. The window closes during the
  update and opens again when it is done.

## 0.1.2

- New option `urakata --version` (short `-V`) prints the version.
- `urakata.exe`, `urakata-watch.exe` and `urakata-app.exe` now carry
  version information, shown in their file properties in Windows.

## 0.1.1

- Maintenance release with no change to the programs. It checks that
  the update from 0.1.0 works.

## 0.1.0

First public release.

urakata is a display helper for Steam Remote Play on Windows. Steam does
the streaming; urakata installs the SudoVDA driver, turns your other
displays off during a stream and brings your usual layout back after it.

- Watcher that starts at logon, with a tray icon
- Settings window with setup checks, watcher control and settings
- One-button driver repair
- Optional Steam library entry, usable from Big Picture and during a
  stream, with controller support
- Layout restore after a crash, a lost connection or sleep
- Update check against GitHub Releases
