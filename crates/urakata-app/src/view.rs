//! What the window shows, built from the status report and the settings.
//! No Windows API here, so the tests run anywhere.

use urakata::checks::{Check, Level, UNTESTED};
use urakata::driver::{self, Health};
use urakata::report::{Device, Display};
use urakata::same_monitor;
use urakata::settings::Settings;
use urakata::update::{self, Release};

/// One status line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub title: String,
    pub level: &'static str,
    pub message: String,
    /// The second line: what to do about it. Empty when nothing is to do.
    pub hint: String,
    /// The button of the line: "driver", "autostart" or "".
    pub action: &'static str,
}

/// Status lines for the checks. The headline says it when the watcher does
/// not run, so that check is left out.
pub fn rows(checks: &[Check]) -> Vec<Row> {
    checks
        .iter()
        .filter(|c| c.name != "watcher_running")
        .map(|c| {
            let (message, hint) = match c.level {
                Level::Ok => (ok_text(c), String::new()),
                _ => problem_text(&c.message),
            };
            Row {
                title: title(c.name).to_string(),
                level: level(c.level),
                message,
                hint,
                action: match c.name {
                    DRIVER => "driver",
                    AUTOSTART => "autostart",
                    _ => "",
                },
            }
        })
        .collect()
}

const DRIVER: &str = "sudovda_driver";
const PRIMARY: &str = "steam_primary_display";
const NVFBC: &str = "steam_nvfbc";
const AUTOSTART: &str = "watcher_autostart";

/// A check without a problem in as few words as possible: the line's title
/// says what it is about.
fn ok_text(c: &Check) -> String {
    match c.name {
        DRIVER => c.message.replacen("driver", "Version", 1),
        NVFBC | "steam_debug_port" => "Off, as it should be".into(),
        AUTOSTART => "The watcher starts with Windows".into(),
        "saved_layout" => match c.message.as_str() {
            "no saved layout" => "Nothing to restore".into(),
            _ => "In use by this stream".into(),
        },
        _ => for_window(&c.message),
    }
}

/// A check message is "what is wrong: what to do". The window shows the
/// two parts as two lines.
fn problem_text(message: &str) -> (String, String) {
    match message.split_once(": ") {
        Some((problem, hint)) => (for_window(problem), for_window(hint) + "."),
        None => (for_window(message), String::new()),
    }
}

/// How many checks are OK, and the level of the worst one. `complete` is
/// false when a part of the report could not be read.
pub fn checks_summary(
    rows: &[Row],
    watcher_running: Option<bool>,
    complete: bool,
) -> (&'static str, String) {
    let ok = rows.iter().filter(|r| r.level == "ok").count();
    let level = ["warn", "unknown"]
        .into_iter()
        .find(|l| rows.iter().any(|r| r.level == *l))
        .unwrap_or(if complete { "ok" } else { "unknown" });
    let text = match rows.len() {
        0 => String::new(),
        // The headline names the watcher when it is stopped.
        _ if level == "ok" && watcher_running == Some(false) => "The other checks are OK.".into(),
        _ if level == "ok" => "The setup is OK.".into(),
        n => format!(
            "{ok} of {n} setup checks {} OK.",
            if ok == 1 { "is" } else { "are" }
        ),
    };
    (level, text)
}

fn title(name: &str) -> &str {
    match name {
        DRIVER => "SudoVDA driver",
        PRIMARY => "Steam primary display",
        NVFBC => "Steam NVFBC capture",
        AUTOSTART => "Start with Windows",
        "steam_debug_port" => "Steam debug port",
        "saved_layout" => "Saved layout",
        other => other,
    }
}

fn level(level: Level) -> &'static str {
    match level {
        Level::Ok => "ok",
        Level::Warn => "warn",
        Level::Unknown => "unknown",
    }
}

/// The check messages name the commands for the console. In the window,
/// the same action is a control on the page.
fn for_window(message: &str) -> String {
    const SWAPS: [(&str, &str); 5] = [
        ("run `urakata driver repair` as admin", "press Repair"),
        ("run `urakata watch --install` again", "press Turn on"),
        ("run `urakata watch --install`", "press Turn on"),
        ("turn it on there", "press Turn on"),
        ("run `urakata restore`", "press Restore displays"),
    ];
    let mut text = message.to_string();
    for (from, to) in SWAPS {
        text = text.replace(from, to);
    }
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => text,
    }
}

/// What the driver line depends on, from a status report: the driver check
/// and whether a stream runs. The driver state is read again when it
/// changes.
pub fn driver_key(checks: &[Check], devices: Option<&[Device]>) -> (Option<String>, bool) {
    let message = checks.iter().find(|c| c.name == DRIVER);
    (
        message.map(|c| c.message.clone()),
        streams(devices).is_some_and(|n| n > 0),
    )
}

/// How many SudoVDA displays exist; `None` when that could not be read.
fn streams(devices: Option<&[Device]>) -> Option<usize> {
    devices?
        .iter()
        .map(|d| d.monitors.as_ref().map(Vec::len))
        .sum()
}

/// Whether a stream can run: `Some(false)` when a part that it needs is
/// missing or set wrong, `None` when such a part is not known. The other
/// checks do not stop a stream.
pub fn ready(checks: &[Check]) -> Option<bool> {
    let mut ready = Some(true);
    for c in checks {
        match c.level {
            _ if ![DRIVER, PRIMARY, NVFBC].contains(&c.name) => {}
            Level::Warn if c.message.contains(UNTESTED) => {}
            Level::Warn => return Some(false),
            Level::Unknown => ready = None,
            Level::Ok => {}
        }
    }
    ready
}

/// The headline of the Status page: does a stream run, and if not, is
/// everything ready for one? Displays that stay off come first.
pub fn headline(
    ready: Option<bool>,
    devices: Option<&[Device]>,
    plan: &Plan,
    watcher_running: Option<bool>,
) -> String {
    let displays = match plan.off {
        1 => "1 display".to_string(),
        n => format!("{n} displays"),
    };
    match streams(devices) {
        None => "Stream state not read".into(),
        Some(0) if plan.off == 1 => format!("{displays} is still off"),
        Some(0) if plan.off > 1 => format!("{displays} are still off"),
        Some(0) => match (watcher_running, ready) {
            (Some(false), _) => "The watcher is stopped".into(),
            (_, Some(false)) => "Not ready to stream".into(),
            (Some(true), Some(true)) => "Ready to stream".into(),
            _ => "Not streaming".into(),
        },
        Some(_) if plan.off > 0 && watcher_running == Some(false) => {
            format!("{displays} may stay off")
        }
        Some(1) => "Streaming".into(),
        Some(n) => format!("Streaming ({n} SudoVDA displays)"),
    }
}

/// The line under the headline: what a stream does to the displays, now or
/// at the next start. `exclusive` is the saved setting. Empty when a part
/// of it is not known.
pub fn details(
    ready: Option<bool>,
    devices: Option<&[Device]>,
    plan: &Plan,
    watcher_running: Option<bool>,
    exclusive: Option<bool>,
) -> String {
    let Some(streams) = streams(devices) else {
        return String::new();
    };
    if plan.unsure {
        return "The saved layout cannot be read. If displays are off, press Restore displays."
            .into();
    }
    if plan.screens.is_empty() {
        return String::new();
    }
    let (are, them) = match plan.off {
        1 => ("1 display is".to_string(), "it"),
        n => (format!("{n} displays are"), "them"),
    };
    match (streams, plan.off, watcher_running) {
        (0, 1.., _) => {
            format!("An earlier stream turned {them} off. Restore displays turns {them} on again.")
        }
        (_, 1.., Some(true)) => format!("{are} off until the stream ends."),
        (_, 1.., Some(false)) => format!(
            "The watcher is stopped, so nothing turns {them} on again after the stream. \
             Restore displays does it now."
        ),
        (_, 1.., None) => format!("{are} off."),
        (0, 0, Some(false)) => "Your displays stay on during a stream.".into(),
        (0, 0, _) if ready == Some(false) => "The lines below say what to fix.".into(),
        (0, 0, Some(true)) => match (exclusive, ready) {
            (Some(true), Some(_)) => {
                "Your displays turn off when a stream starts, and on again when it ends.".into()
            }
            (Some(true), None) => "Your displays are set to turn off when a stream starts.".into(),
            (Some(false), _) => {
                "Your displays stay on during a stream, as you chose in Settings.".into()
            }
            (None, _) => String::new(),
        },
        (0, 0, None) => String::new(),
        (_, 0, _) if plan.stream_alone => "Only the stream display is on.".into(),
        (_, 0, _) => "Your displays are on.".into(),
    }
}

/// Whether displays are off, or can be, that nothing turns on again by
/// itself.
pub fn needs_restore(
    devices: Option<&[Device]>,
    plan: &Plan,
    watcher_running: Option<bool>,
) -> bool {
    plan.unsure || plan.off > 0 && (streams(devices) == Some(0) || watcher_running == Some(false))
}

/// One display in the plan of the Status page, in desktop pixels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Screen {
    pub name: String,
    pub detail: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub on: bool,
    /// The display of the stream, or its place when no stream runs.
    pub stream: bool,
}

/// The displays as Windows arranges them.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Plan {
    pub screens: Vec<Screen>,
    pub width: i32,
    pub height: i32,
    /// How many of the PC's own displays are off.
    pub off: usize,
    /// The plan has no display of the PC itself.
    pub stream_alone: bool,
    /// The saved layout could not be read, so displays that are off can be
    /// missing.
    pub unsure: bool,
}

/// The size of the stream display when none is there: only its shape
/// matters.
const NO_STREAM: (u32, u32) = (1920, 1080);

/// The plan for the displays that are active now and the layout saved at
/// the start of a stream. The PC's own displays keep the places they have
/// without a stream; one that is off now is only in the saved layout. The
/// stream display stands apart at the right: Windows gives it the place of
/// a display that it replaces, or one that means nothing to the user. It
/// has a place there without a stream too.
pub fn plan(active: &[Display], saved: Result<Option<&[Display]>, &str>) -> Plan {
    let unsure = saved.is_err();
    let saved = saved.unwrap_or(None);
    let own: Vec<&Display> = saved
        .unwrap_or(active)
        .iter()
        .filter(|d| !d.sudovda)
        .collect();
    let no_stream = Display {
        sudovda: true,
        width: NO_STREAM.0,
        height: NO_STREAM.1,
        ..Display::default()
    };
    let mut others: Vec<&Display> = active
        .iter()
        .filter(|a| a.sudovda || saved.is_some() && !own.iter().any(|d| same_monitor(d, a)))
        .collect();
    let streaming = others.iter().any(|d| d.sudovda);
    if own.is_empty() && others.is_empty() {
        return Plan {
            unsure,
            ..Plan::default()
        };
    }
    if !streaming {
        others.push(&no_stream);
    }
    let is_on = |d: &Display| {
        if d.sudovda {
            streaming
        } else {
            saved.is_none() || active.iter().any(|a| same_monitor(d, a))
        }
    };
    let mut plan = Plan {
        off: own.iter().filter(|d| !is_on(d)).count(),
        stream_alone: own.is_empty(),
        unsure,
        ..Plan::default()
    };
    for group in [own, others] {
        let left = plan.width;
        let gap = if left > 0 { plan.height / 4 } else { 0 };
        let Some(min_x) = group.iter().map(|d| d.x).min() else {
            continue;
        };
        let min_y = group.iter().map(|d| d.y).min().unwrap_or(0);
        let max_y = group.iter().map(|d| d.y + d.height as i32).max();
        let height = max_y.unwrap_or(0) - min_y;
        // The two groups stand at the same middle line.
        let down = (plan.height - height).max(0) / 2;
        let up = (height - plan.height).max(0) / 2;
        for s in &mut plan.screens {
            s.y += up;
        }
        plan.height = plan.height.max(height);
        let first = plan.screens.len();
        for d in group {
            let on = is_on(d);
            let screen = Screen {
                name: screen_name(d),
                detail: match (on, d.sudovda) {
                    (true, _) => format!("{} × {}", d.width, d.height),
                    (false, true) => "No stream".into(),
                    (false, false) => "Off".into(),
                },
                x: left + gap + d.x - min_x,
                y: down + d.y - min_y,
                width: d.width as i32,
                height: d.height as i32,
                on,
                stream: d.sudovda,
            };
            plan.width = plan.width.max(screen.x + screen.width);
            // Displays that show the same picture share one place.
            match plan.screens[first..]
                .iter_mut()
                .find(|s| (s.x, s.y) == (screen.x, screen.y))
            {
                Some(same) => {
                    same.name = format!("{} + {}", same.name, screen.name);
                    if screen.on && !same.on {
                        same.on = true;
                        same.detail = screen.detail;
                    }
                }
                None => plan.screens.push(screen),
            }
        }
    }
    plan
}

fn screen_name(d: &Display) -> String {
    if d.sudovda {
        "Stream display".into()
    } else if d.monitor_name.is_empty() {
        // A laptop's own panel often has no name.
        d.gdi_name.replace(r"\\.\DISPLAY", "Display ")
    } else {
        d.monitor_name.clone()
    }
}

/// Settings from the window's fields. A spin box value below 0 is 0.
pub fn settings_from(
    exclusive: bool,
    start_delay: i32,
    guard: i32,
    reapply: i32,
    tray_icon: bool,
) -> Settings {
    let n = |v: i32| u32::try_from(v).unwrap_or(0);
    Settings {
        exclusive,
        start_delay_s: n(start_delay),
        guard_s: n(guard),
        guard_reapply: n(reapply),
        tray_icon,
    }
    .clamped()
}

/// The driver part of the driver line, for a driver that needs work.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct DriverView {
    /// What to do; empty when the driver works.
    pub hint: String,
    /// What was found, for the list of all checks.
    pub details: String,
    /// Text of the repair button; empty when the driver works.
    pub button: &'static str,
    pub can_repair: bool,
}

/// The driver part for a read of the driver state.
pub fn driver_view(state: Result<&driver::State, &str>) -> DriverView {
    let state = match state {
        Ok(s) => s,
        Err(e) => {
            return DriverView {
                hint: for_window(e),
                ..DriverView::default()
            };
        }
    };
    let button = match state.health() {
        Health::Ok => return DriverView::default(),
        Health::Missing => "Install",
        Health::Broken => "Repair",
    };
    let can_repair = !state.stream_active;
    let hint = if can_repair {
        format!("Press {button}. Windows asks for admin rights.")
    } else {
        format!("End the stream, then press {button}.")
    };
    // The first line of the console text is the health, which the check
    // says already.
    let details: Vec<String> = driver::status_text(state)
        .lines()
        .skip(1)
        .map(|l| for_window(l.trim()))
        .collect();
    DriverView {
        hint,
        details: details.join("\n"),
        button,
        can_repair,
    }
}

/// The notice for `urakata driver repair` with its exit code and the text
/// of its `--log` file.
pub fn repair_result(code: u32, log: Option<&str>) -> Result<String, String> {
    let log = log.unwrap_or("");
    match code {
        0 => {
            let mut text = if log.starts_with(driver::NOTHING_TO_DO) {
                "The driver needed no repair.".to_string()
            } else {
                "The driver was repaired.".to_string()
            };
            if log.contains(driver::RESTART_NOTE) {
                text.push(' ');
                text.push_str(driver::RESTART_NOTE);
            }
            Ok(text)
        }
        3 => Err("The repair ran, but the driver still needs a repair. \
                  See driver-repair.log in the log folder."
            .into()),
        _ => {
            // The log ends with the error line, then "exit code N".
            let reason = log
                .lines()
                .map(str::trim)
                .rfind(|l| !l.is_empty() && !l.starts_with("exit code"))
                .map(|l| l.strip_prefix("urakata: ").unwrap_or(l));
            Err(match reason {
                Some(r) => for_window(&format!("The repair failed: {r}")),
                None => format!("The repair failed (exit code {code})."),
            })
        }
    }
}

/// The notice for an update check. Empty for a newer release: it gets its
/// own line.
pub fn update_text(release: Option<&Release>) -> String {
    match release {
        None => format!("urakata {} is up to date.", update::CURRENT),
        Some(_) => String::new(),
    }
}

/// The notice after the installer started. The installer closes this
/// window; it opens it again unless the window runs in Big Picture.
pub fn installing_text(version: &str, reopens: bool) -> String {
    if reopens {
        format!(
            "Installing urakata {version}. This window closes and opens again when the update is done."
        )
    } else {
        format!(
            "Installing urakata {version}. This window closes; open it again when the update is done."
        )
    }
}

/// The notice when the update did not start.
pub fn install_error(error: &str) -> String {
    format!(
        "The update did not start: {}.",
        error.trim_end().trim_end_matches('.')
    )
}

/// What the full-screen window shows at least, in logical pixels. Less
/// high than the window on the desktop, so that the text stays large.
const VIEW: (f32, f32) = (900.0, 600.0);

/// The scale for the full-screen window in Big Picture: as large as the
/// screen allows for a view of 900 x 600, never below 1 nor above 4, in
/// steps of 0.05. `width` and `height` are the screen's physical pixels.
pub fn big_picture_scale(width: u32, height: u32) -> f32 {
    let fit = (width as f32 / VIEW.0).min(height as f32 / VIEW.1);
    ((fit * 20.0).floor() / 20.0).clamp(1.0, 4.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(name: &'static str, level: Level, message: &str) -> Check {
        Check {
            name,
            level,
            message: message.into(),
        }
    }

    #[test]
    fn rows_use_window_words() {
        let checks = [
            check("sudovda_driver", Level::Ok, "driver 1.10.9.289"),
            check("watcher_running", Level::Ok, "a watcher runs"),
            check(
                "watcher_autostart",
                Level::Warn,
                "the watcher does not start at logon: run `urakata watch --install`",
            ),
            check("new_check", Level::Unknown, "not read"),
        ];
        let rows = rows(&checks);
        // The headline says it when the watcher does not run.
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].title, "SudoVDA driver");
        assert_eq!(rows[0].level, "ok");
        assert_eq!(rows[0].message, "Version 1.10.9.289");
        assert_eq!(rows[0].action, "driver");
        assert_eq!(rows[1].title, "Start with Windows");
        assert_eq!(rows[1].message, "The watcher does not start at logon");
        assert_eq!(rows[1].hint, "Press Turn on.");
        assert_eq!(rows[1].action, "autostart");
        assert_eq!(rows[2].title, "new_check");
        assert_eq!(rows[2].level, "unknown");
        assert_eq!(rows[2].message, "Not read");
        assert_eq!(rows[2].action, "");
        assert_eq!(
            checks_summary(&rows, Some(true), true),
            ("warn", "1 of 3 setup checks is OK.".into())
        );
        assert_eq!(
            checks_summary(&rows[..1], Some(true), true),
            ("ok", "The setup is OK.".into())
        );
        assert_eq!(
            checks_summary(&rows[..1], Some(false), true),
            ("ok", "The other checks are OK.".into())
        );
        assert_eq!(
            checks_summary(&rows[..1], Some(true), false),
            ("unknown", "1 of 1 setup checks is OK.".into())
        );
        assert_eq!(checks_summary(&rows[2..], Some(true), true).0, "unknown");
        assert_eq!(checks_summary(&[], None, true).1, "");
    }

    /// Builds the real messages of `checks::evaluate`, so that a changed
    /// message in checks.rs fails here instead of showing a console
    /// command in the window.
    #[test]
    fn real_check_messages_get_titles_and_no_commands() {
        use urakata::checks::{Autostart, Setup, evaluate};
        let idle = [device(Some(&[]))];
        let setups = [
            Setup {
                driver_health: Some(Health::Broken),
                steam_debug_flag: Some(true),
                autostart: Some(Autostart::default()),
                watcher_running: Some(false),
                session_file: Some(true),
                ..Setup::default()
            },
            Setup {
                autostart: Some(Autostart {
                    command: Some("x".into()),
                    program_exists: Some(false),
                    disabled: Some(false),
                }),
                ..Setup::default()
            },
            Setup {
                autostart: Some(Autostart {
                    command: Some("x".into()),
                    program_exists: Some(true),
                    disabled: Some(true),
                }),
                ..Setup::default()
            },
        ];
        for setup in &setups {
            let checks = evaluate(Some(&idle), setup);
            for c in &checks {
                if c.name != "watcher_running" {
                    assert_ne!(title(c.name), c.name, "no title for {}", c.name);
                }
            }
            for row in rows(&checks) {
                assert!(!row.message.contains('`'), "{}", row.message);
                assert!(!row.hint.contains('`'), "{}", row.hint);
                // The line has the button for it.
                if row.action == "autostart" && row.level == "warn" {
                    assert_eq!(row.hint, "Press Turn on.");
                }
            }
        }
    }

    /// The short texts for a check without a problem hold for the messages
    /// that `checks::evaluate` gives.
    #[test]
    fn checks_without_a_problem_are_short() {
        use urakata::checks::{Autostart, Setup, SteamSettings, evaluate};
        let adapter = |monitors: &[&str]| Device {
            started: Some(true),
            driver_version: Some(driver::PACKAGE_DRIVER_VERSION.into()),
            ..device(Some(monitors))
        };
        let setup = |session_file| Setup {
            driver_health: Some(Health::Ok),
            steam: Some(SteamSettings {
                account: "1".into(),
                custom_display_device: Some("SUDOVDA".into()),
                enable_capture_nvfbc: Some("0".into()),
            }),
            steam_debug_flag: Some(false),
            autostart: Some(Autostart {
                command: Some("x".into()),
                program_exists: Some(true),
                disabled: Some(false),
            }),
            watcher_running: Some(true),
            session_file: Some(session_file),
        };
        let texts = |checks: &[Check]| -> Vec<String> {
            assert!(checks.iter().all(|c| c.level == Level::Ok), "{checks:?}");
            rows(checks).into_iter().map(|r| r.message).collect()
        };
        let version = format!("Version {}", driver::PACKAGE_DRIVER_VERSION);
        let idle = evaluate(Some(&[adapter(&[])]), &setup(false));
        assert_eq!(
            texts(&idle),
            [
                version.as_str(),
                "Steam streams on the SudoVDA display",
                "Off, as it should be",
                "Off, as it should be",
                "The watcher starts with Windows",
                "Nothing to restore"
            ]
        );
        assert_eq!(ready(&idle), Some(true));
        // It works too, so it does not stop a stream.
        let untested = Device {
            driver_version: Some("1.0".into()),
            ..adapter(&[])
        };
        let untested = evaluate(Some(&[untested]), &setup(false));
        assert_eq!(untested[0].level, Level::Warn);
        assert_eq!(ready(&untested), Some(true));
        assert_eq!(ready(&evaluate(Some(&[]), &setup(false))), Some(false));
        assert_eq!(ready(&evaluate(None, &setup(false))), None);
        let streaming = evaluate(Some(&[adapter(&["M1"])]), &setup(true));
        assert_eq!(texts(&streaming)[5], "In use by this stream");
    }

    fn device(monitors: Option<&[&str]>) -> Device {
        Device {
            monitors: monitors.map(|m| m.iter().map(|s| s.to_string()).collect()),
            ..Device::default()
        }
    }

    #[test]
    fn headlines() {
        let idle: &[Device] = &[device(Some(&[]))];
        let one: &[Device] = &[device(Some(&["M1"]))];
        let two: &[Device] = &[device(Some(&["M1", "M2"]))];
        let unread: &[Device] = &[device(None)];
        let on = Plan::default();
        let text = |devices, watcher| headline(Some(true), devices, &on, watcher);
        assert_eq!(text(None, Some(true)), "Stream state not read");
        assert_eq!(text(Some(unread), None), "Stream state not read");
        assert_eq!(text(Some(one), Some(false)), "Streaming");
        assert_eq!(text(Some(two), None), "Streaming (2 SudoVDA displays)");
        assert_eq!(text(Some(idle), Some(true)), "Ready to stream");
        assert_eq!(text(Some(&[]), Some(true)), "Ready to stream");
        assert_eq!(text(Some(idle), Some(false)), "The watcher is stopped");
        assert_eq!(text(Some(idle), None), "Not streaming");
        let text = |checks: &[Check]| headline(ready(checks), Some(idle), &on, Some(true));
        let ok = check(NVFBC, Level::Ok, "");
        assert_eq!(
            text(&[ok.clone(), check(DRIVER, Level::Warn, "")]),
            "Not ready to stream"
        );
        assert_eq!(
            text(&[ok, check(DRIVER, Level::Unknown, "")]),
            "Not streaming"
        );
        // The debug port does not stop a stream.
        let port = [check("steam_debug_port", Level::Warn, "")];
        assert_eq!(text(&port), "Ready to stream");
        // Displays that nothing turns on again come before all that.
        let off = Plan {
            off: 2,
            ..Plan::default()
        };
        let text = |devices, watcher| headline(Some(true), devices, &off, watcher);
        assert_eq!(text(Some(one), Some(true)), "Streaming");
        assert_eq!(text(Some(one), Some(false)), "2 displays may stay off");
        for watcher in [Some(true), Some(false), None] {
            assert_eq!(text(Some(idle), watcher), "2 displays are still off");
        }
    }

    fn display(path: &str, x: i32, y: i32, width: u32, height: u32) -> Display {
        Display {
            gdi_name: r"\\.\DISPLAY7".into(),
            monitor_name: path.into(),
            monitor_path: path.into(),
            sudovda: path == "stream",
            x,
            y,
            width,
            height,
            ..Display::default()
        }
    }

    fn places(p: &Plan) -> Vec<(&str, &str, i32, i32, bool)> {
        p.screens
            .iter()
            .map(|s| (s.name.as_str(), s.detail.as_str(), s.x, s.y, s.on))
            .collect()
    }

    #[test]
    fn plan_without_a_stream() {
        // The second display is left of and above the primary.
        let active = [
            display("A", 0, 0, 3840, 2160),
            display("B", -1920, -200, 1920, 1080),
        ];
        let p = plan(&active, Ok(None));
        assert_eq!(
            places(&p),
            [
                ("A", "3840 × 2160", 1920, 200, true),
                ("B", "1920 × 1080", 0, 0, true),
                ("Stream display", "No stream", 6350, 640, false)
            ]
        );
        assert_eq!((p.width, p.height), (8270, 2360));
        assert_eq!(p.off, 0);
        assert!(plan(&[], Ok(None)).screens.is_empty());

        let unnamed = Display {
            monitor_name: String::new(),
            ..display("A", 0, 0, 1920, 1080)
        };
        // No path either: it is still one display, and on.
        let unnamed = Display {
            monitor_path: String::new(),
            ..unnamed
        };
        let p = plan(&[unnamed], Ok(None));
        assert_eq!(places(&p)[0], ("Display 7", "1920 × 1080", 0, 0, true));
    }

    #[test]
    fn plan_during_a_stream() {
        let own = [
            display("A", 0, 0, 2000, 1000),
            display("B", 2000, 0, 1000, 1000),
        ];
        // The other displays are off: the stream display took over (0, 0).
        // The layout was saved after the stream display came.
        let mut saved = own.to_vec();
        saved.push(display("stream", 3000, 0, 1280, 720));
        let p = plan(&[display("stream", 0, 0, 1280, 720)], Ok(Some(&saved)));
        assert_eq!(
            places(&p),
            [
                ("A", "Off", 0, 0, false),
                ("B", "Off", 2000, 0, false),
                ("Stream display", "1280 × 720", 3250, 140, true)
            ]
        );
        assert_eq!((p.width, p.height), (4530, 1000));

        // They stay on: same places, and the stream display apart.
        let mut active = own.to_vec();
        active.push(display("stream", 3000, 0, 1280, 720));
        assert_eq!(
            places(&plan(&active, Ok(None))),
            [
                ("A", "2000 × 1000", 0, 0, true),
                ("B", "1000 × 1000", 2000, 0, true),
                ("Stream display", "1280 × 720", 3250, 140, true)
            ]
        );

        // A stream display that is higher than the others.
        let active = [
            display("A", 0, 0, 1000, 600),
            display("stream", 1000, 0, 1600, 1000),
        ];
        let p = plan(&active, Ok(None));
        assert_eq!(places(&p)[0], ("A", "1000 × 600", 0, 200, true));
        assert_eq!(places(&p)[1].3, 0);
        assert_eq!(p.height, 1000);
    }

    #[test]
    fn plan_of_mirrored_displays() {
        let both = [
            display("A", 0, 0, 1920, 1080),
            display("B", 0, 0, 1920, 1080),
        ];
        let p = plan(&both, Ok(None));
        assert_eq!(places(&p)[0], ("A + B", "1920 × 1080", 0, 0, true));
        assert_eq!((p.screens.len(), p.off), (2, 0));
        // One of the two is off now.
        for on in &both {
            let p = plan(std::slice::from_ref(on), Ok(Some(&both)));
            assert_eq!(places(&p)[0], ("A + B", "1920 × 1080", 0, 0, true));
            assert_eq!((p.screens.len(), p.off), (2, 1));
        }
    }

    #[test]
    fn details_say_what_happens_to_the_displays() {
        let idle: &[Device] = &[device(Some(&[]))];
        let streaming: &[Device] = &[device(Some(&["M1"]))];
        let own = [display("A", 0, 0, 1920, 1080)];
        let on = plan(&own, Ok(None));
        let only_stream = [display("stream", 0, 0, 1280, 720)];
        let off = plan(&only_stream, Ok(Some(&own)));
        let left_off = plan(&[], Ok(Some(&own)));
        let alone = plan(&only_stream, Ok(None));
        let unsure = plan(&only_stream, Err("damaged"));
        let text = |devices, plan, watcher, exclusive| {
            details(
                Some(true),
                Some(devices),
                plan,
                Some(watcher),
                Some(exclusive),
            )
        };
        assert!(text(idle, &on, true, true).starts_with("Your displays turn off when"));
        assert!(text(idle, &on, true, false).starts_with("Your displays stay on"));
        assert_eq!(
            text(idle, &on, false, true),
            "Your displays stay on during a stream."
        );
        assert_eq!(
            text(streaming, &off, true, true),
            "1 display is off until the stream ends."
        );
        assert!(text(streaming, &off, false, true).contains("nothing turns it on again"));
        assert_eq!(text(streaming, &on, true, false), "Your displays are on.");
        assert_eq!(
            text(streaming, &alone, true, true),
            "Only the stream display is on."
        );
        assert!(text(streaming, &unsure, true, true).contains("cannot be read"));
        assert!(text(idle, &unsure, true, true).contains("cannot be read"));
        assert!(text(idle, &left_off, true, true).contains("Restore displays"));
        assert_eq!(details(Some(true), None, &on, Some(true), Some(true)), "");
        assert_eq!(details(Some(true), Some(idle), &on, None, Some(true)), "");
        assert_eq!(text(idle, &Plan::default(), true, true), "");

        assert_eq!(
            details(None, Some(idle), &on, Some(true), Some(true)),
            "Your displays are set to turn off when a stream starts."
        );
        // Without the driver a stream turns nothing off.
        let text =
            |plan, watcher| details(Some(false), Some(idle), plan, Some(watcher), Some(true));
        assert_eq!(text(&on, true), "The lines below say what to fix.");
        assert!(text(&on, false).starts_with("Your displays stay on"));
        assert!(text(&left_off, true).contains("Restore displays"));

        assert!(needs_restore(Some(idle), &left_off, Some(true)));
        assert!(needs_restore(Some(streaming), &off, Some(false)));
        assert!(!needs_restore(Some(streaming), &off, Some(true)));
        assert!(!needs_restore(Some(idle), &on, Some(false)));
        assert!(!needs_restore(Some(streaming), &alone, Some(false)));
        assert!(needs_restore(Some(streaming), &unsure, Some(true)));
    }

    #[test]
    fn driver_key_follows_the_check_and_the_stream() {
        let checks = |message| [check(DRIVER, Level::Warn, message)];
        let idle: &[Device] = &[device(Some(&[]))];
        let streaming: &[Device] = &[device(Some(&["M1"]))];
        let key = driver_key(&checks("a"), Some(idle));
        assert_eq!(key, driver_key(&checks("a"), Some(idle)));
        assert_ne!(key, driver_key(&checks("b"), Some(idle)));
        assert_ne!(key, driver_key(&checks("a"), Some(streaming)));
    }

    #[test]
    fn settings_from_fields() {
        assert_eq!(settings_from(true, 3, 20, 3, true), Settings::default());
        let s = settings_from(false, -5, 9999, 2, false);
        assert_eq!(s.start_delay_s, 0);
        assert_eq!(s.guard_s, urakata::settings::MAX_GUARD_S);
        assert!(!s.exclusive);
        assert!(!s.tray_icon);
    }

    fn healthy_device() -> driver::DeviceState {
        driver::DeviceState {
            instance_id: r"ROOT\DISPLAY\0000".into(),
            present: true,
            started: true,
            problem_code: None,
            driver_version: Some(driver::PACKAGE_DRIVER_VERSION.into()),
            driver_inf: Some("oem1.inf".into()),
        }
    }

    #[test]
    fn driver_section() {
        let ok = driver::State {
            devices: vec![healthy_device()],
            certificate: [true, true],
            ..driver::State::default()
        };
        assert_eq!(driver_view(Ok(&ok)), DriverView::default());

        let broken = driver::State {
            certificate: [true, false],
            ..ok.clone()
        };
        let v = driver_view(Ok(&broken));
        assert_eq!(v.button, "Repair");
        assert!(v.can_repair);
        assert!(v.hint.starts_with("Press Repair. Windows asks"));
        assert!(v.details.contains(r"Device ROOT\DISPLAY\0000: driver"));
        assert!(v.details.contains("TrustedPublisher: missing"));
        assert!(!v.details.contains('`'));

        let streaming = driver::State {
            stream_active: true,
            ..broken
        };
        let v = driver_view(Ok(&streaming));
        assert!(!v.can_repair);
        assert!(v.hint.starts_with("End the stream, then press Repair."));

        let v = driver_view(Ok(&driver::State::default()));
        assert_eq!(v.button, "Install");
        assert!(v.can_repair);

        let v = driver_view(Err("access denied"));
        assert_eq!(v.button, "");
        assert!(!v.can_repair);
        assert_eq!(v.hint, "Access denied");
    }

    #[test]
    fn repair_results() {
        assert_eq!(
            repair_result(
                0,
                Some("Nothing to do.\nSudoVDA driver: ok\r\nexit code 0\r\n")
            ),
            Ok("The driver needed no repair.".into())
        );
        assert_eq!(
            repair_result(
                0,
                Some("installed\nSudoVDA driver: ok\nWindows asks for a restart to finish.")
            ),
            Ok("The driver was repaired. Windows asks for a restart to finish.".into())
        );
        assert!(
            repair_result(3, None)
                .unwrap_err()
                .contains("still needs a repair")
        );
        assert_eq!(
            repair_result(
                1,
                Some("urakata: a SudoVDA display is active (a stream runs); end the stream first\r\nexit code 1\r\n")
            ),
            Err("The repair failed: a SudoVDA display is active (a stream runs); end the stream first".into())
        );
        assert_eq!(
            repair_result(1, None),
            Err("The repair failed (exit code 1).".into())
        );
    }

    #[test]
    fn big_picture_scales() {
        assert_eq!(big_picture_scale(1920, 1080), 1.8);
        assert_eq!(big_picture_scale(3840, 2160), 3.6);
        // iPhone, wide: the height sets it.
        assert_eq!(big_picture_scale(2556, 1179), 1.95);
        assert_eq!(big_picture_scale(1280, 720), 1.2);
        assert_eq!(big_picture_scale(800, 600), 1.0);
        assert_eq!(big_picture_scale(7680, 4320), 4.0);
        assert_eq!(big_picture_scale(0, 0), 1.0);
    }

    #[test]
    fn update_texts() {
        assert!(update_text(None).ends_with("is up to date."));
        let r = Release {
            version: "9.0.0".into(),
            setup_name: String::new(),
            setup_url: String::new(),
            sha256_url: String::new(),
        };
        assert_eq!(update_text(Some(&r)), "");
        assert!(installing_text("9.0.0", true).contains("opens again"));
        assert!(!installing_text("9.0.0", false).contains("opens again"));
        assert_eq!(
            install_error("a SudoVDA display is active (a stream runs); update after the stream"),
            "The update did not start: a SudoVDA display is active (a stream runs); update after the stream."
        );
    }
}
