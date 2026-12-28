# Logo

The mark is *Maku* (幕, the stage curtain): the PC display is the stage,
the curtain opens, and the light of the show comes out.

| File | Use |
| --- | --- |
| `urakata.svg` | Stream active: curtain open. Source for 40 px and larger. |
| `urakata-small.svg` | Same, simpler drawing for 32 px and smaller. |
| `urakata-idle.svg` | Idle: curtain closed, grey frame. |
| `urakata-idle-small.svg` | Idle, for 32 px and smaller. |
| `urakata.ico`, `urakata-idle.ico` | 16, 20, 24, 32, 40, 48, 64, 128, 256 px. |
| `urakata-256.png` | Active state, 256 px. |

The SVG files are the source. The frame goes from `#ff00ff` to `#03edf9`.
The light behind the curtain has the colours that a display which is on
has in the settings window (`sun-high`, `sun-middle` and `sun-low` in
`crates/urakata-app/ui/parts.slint`).

In the small drawing, the light is brighter at the floor and ends at a
pixel edge of the 16 px icon, so it does not mix with the frame.

To rebuild an `.ico`: render the SVG to PNG at each size with a browser
engine (small SVG for 16 to 32 px, large SVG above), then
`convert urakata-16.png ... urakata-256.png urakata.ico` (ImageMagick).

Where the icons are used:

- `icons.rc` puts both `.ico` files into `urakata.exe`,
  `urakata-watch.exe` and `urakata-app.exe` (`crates/urakata/winres.rs`,
  used by the build scripts of the two crates, includes it together with
  the version resource). Number 1 is the open curtain, which Explorer shows;
  number 2 is the closed curtain.
- The tray icon of the watcher loads them by these numbers: closed curtain
  while no stream runs, open curtain while one runs.
- The installer uses `urakata.ico` (`SetupIconFile`).
- The settings window uses `crates/urakata-app/ui/icon.png`, which is
  `urakata-small.svg` at 64 px. Render it again when the logo changes.
