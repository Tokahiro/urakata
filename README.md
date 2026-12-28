# urakata

[![CI](../../actions/workflows/ci.yml/badge.svg)](../../actions/workflows/ci.yml)

Windows app that turns your other displays off while you stream from your PC with Steam Remote Play
(Steam Link), and turns them back on afterwards. Urakata (裏方) is Japanese for the backstage crew of
a theater.

![During the stream, the two monitors of the PC are off and the picture is on the phone. After the stream, both monitors are on again.](docs/images/hero.svg)

Steam does the streaming. With the SudoVDA driver, which the urakata setup installs, Steam can make
a virtual display that fits your phone, tablet, laptop or TV. urakata then turns the other displays
off, so Windows and games open on the one you see.

## Features

- Runs in the background from logon, with a tray icon
- Brings your display layout back after the stream, also after a crash, a lost connection or sleep
- Settings window that checks the setup and can repair the driver
- Optional entry in the Steam library: opens the settings window from Big Picture or during a
  stream, and works with a controller
- Updates from the settings window or the command line

urakata does not capture the picture. It changes Steam's files only when you add or remove the
library entry.

## Getting started

You need 64-bit (x64) Windows 10 (version 2004 or newer) or Windows 11, and a Steam client from
April 2026 or newer.

1. Download `urakata-setup-<version>.exe` from the
   [latest release](https://github.com/Tokahiro/urakata/releases/latest) and run it. Windows
   SmartScreen can warn, because the setup has no code signature yet
   ([what to do](docs/install.md#smartscreen)).
2. Keep the start at logon on. On the **SudoVDA driver** page, keep the preselected choice. Windows
   asks for admin rights if the driver has to be installed or repaired.
3. In Steam, open **Settings > Remote Play**, turn on **Enable Advanced Host Options** and open
   **Advanced Host Options**. Set **Primary display while streaming** to **SudoVDA**, and turn off
   **Use NVFBC capture on NVIDIA GPU**.
4. Open **urakata** from the Start menu. The **Status** page shows what is still missing in the
   setup.

Then stream as usual. [Install](docs/install.md) and [Setup](docs/setup.md) have the details of each
step.

![Status page of the settings window: no stream runs, both displays are on, and the setup has no problem.](docs/images/settings-status.png)

> [!NOTE]
> urakata was tested only on Windows 11 with an NVIDIA graphics card.

## Documentation

- [Install, update and uninstall](docs/install.md)
- [Setup and daily use](docs/setup.md)
- [Command line](docs/commands.md)
- [Troubleshooting](docs/troubleshooting.md)
- [Contributing](CONTRIBUTING.md)

## License

[GPL-3.0-only](LICENSE). The setup also contains the SudoVDA driver by SudoMaker, fonts and icons,
which have [their own licenses](installer/THIRD-PARTY.txt).
