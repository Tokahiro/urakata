# Setup and daily use

- [First run](#first-run)
- [Stream as usual](#stream-as-usual)
- [The settings window](#the-settings-window)
- [The tray icon](#the-tray-icon)

## First run

Do these steps once, after the [install](install.md).

### 1. Set Steam up

1. Open Steam on the PC (the host).
2. Go to **Steam > Settings > Remote Play**. Turn on **Enable Advanced
   Host Options**, then open **Advanced Host Options**.
3. Set **Primary display while streaming** to **SudoVDA** (the list can
   show it with a number, for example "3: SudoVDA").
4. Turn off **Use NVFBC capture on NVIDIA GPU**. With NVFBC on, the
   picture on the SudoVDA display can break (missing windows, green
   areas).

### 2. Check the status

Open **urakata** from the Start menu. The **Status** page shows your
displays as Windows arranges them, light when on and dark when off. The
curtain behind them opens to the stream display when a stream starts. When
everything is right, the title says **Ready to stream**.

A problem shows below the displays with a yellow triangle, and its text
says what to do. A question mark means urakata could not read that part.
**Show all checks** shows the checks without a problem too.

![Status page](images/settings-status.png)

The checks:

| Check | What it means |
| --- | --- |
| SudoVDA driver | The driver is installed and works. When it needs a repair, the button is on the same line. |
| Steam primary display | Steam streams on the SudoVDA display (step 1). |
| Steam NVFBC capture | NVFBC capture is off (step 1). |
| Steam debug port | A warning when Steam's remote debugging port is on. urakata does not need it. See [Troubleshooting](troubleshooting.md#steam-debug-port-warning). |
| Start with Windows | The watcher starts when you log on to Windows. When it does not, press **Turn on** on the same line. |
| Saved layout | A warning when a display layout from an earlier stream is still saved. The watcher removes it when its displays are back as saved, or press **Restore displays** at the top of the page. |

Press **Check again** after you change something.

### 3. Add urakata to the Steam library (optional)

With this entry you can open the settings window from Big Picture and
from your client during a stream.

1. Exit Steam (**Steam > Exit**).
2. Open a terminal (PowerShell) and run:

   ```powershell
   & "$env:LOCALAPPDATA\Programs\urakata\urakata.exe" steam-entry --add
   ```

3. Start Steam. Your library now has **urakata**, with its own icon and
   artwork.

The entry is added for each Steam account on the PC. Your other
non-Steam games stay as they are.

## Stream as usual

Start a stream from your client as usual. You do not need to do anything
in urakata:

1. Steam makes a SudoVDA display that fits your client.
2. After a short delay (3 seconds by default), the watcher turns your
   other displays off. Only the stream display stays on.
3. When the stream ends, the other displays come back in their usual
   layout.

The tray icon shows an open curtain while a stream runs, and a closed
curtain without a stream.

If the client loses its connection (for example, you close the app or
lose Wi-Fi), Steam ends the stream only after about 3 to 4 minutes. Your
displays come back then. To get them back at once, use **Restore
displays** in the tray menu.

## The settings window

Open it from the Start menu, from the tray menu (**Open settings**), or
from the Steam library entry.

| Page | What you can do |
| --- | --- |
| Status | See whether a stream runs, which displays are on, and what is wrong with the setup. Fix it there: start the watcher, repair the driver, turn the displays on again. |
| Settings | Change what happens during a stream (see below). Start or stop the watcher, and choose whether it starts with Windows. |
| About | See the version. Look for updates. Open the folder with the log and the settings. |

![Settings page](images/settings-settings.png)

### Watcher settings

| Setting | Default | What it does |
| --- | --- | --- |
| Turn my displays off / Keep my displays on | Turn off | What happens to your displays during a stream. With **Keep my displays on**, the watcher only cleans up after a stream. |
| Start delay | 3 s | Wait after the stream display appears, so Steam can set its own layout first. |
| Repeat for | 20 s | For this time after the start, the watcher turns the displays off again if another program turns them on. 0 turns this off. |
| Repeat at most | 3 times | How many times the watcher may turn the displays off again. |
| Tray icon | On | Shows the watcher's icon in the notification area, with a menu. |

Changes are saved at once. The tray icon follows within a few seconds,
the rest counts from the next stream on. **Reset** sets these values
back to the defaults.

### Use it with a controller

When you open the window from the Steam library entry, it fills the
screen, so it fits Big Picture and the stream. It works with a
controller:

- D-pad or left stick: move between items.
- **A**: select.
- **B** (or **View**): back to the sidebar; from the sidebar, close the
  window.
- **LB** and **RB**: previous and next page.

## The tray icon

Right-click the urakata icon in the notification area:

- **Open settings**: opens the settings window.
- **Restore displays**: turns all displays on again in their usual
  layout. Use it if a stream left them off.
- **Stop watcher**: stops the watcher until the next logon, or until you
  start it on the **Status** page.

To hide the icon, turn off **Tray icon** on the **Settings** page. The
watcher keeps running.
