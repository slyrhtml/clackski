//! Updates from GitHub releases: look for a newer one, offer it, and on request
//! download, verify, swap in and relaunch. This is the app's only network use.
//! Nothing about the user or what they type is sent.

use crate::{config, engine::Engine};
use std::{
    fs,
    os::unix::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{Arc, Mutex, OnceLock},
    thread,
    time::{Duration, Instant},
};

const RELEASES: &str = "https://github.com/slyrhtml/clackski/releases";
const FIRST_CHECK: Duration = Duration::from_secs(2);
const INTERVAL: Duration = Duration::from_secs(10 * 60);
const RETRY: Duration = Duration::from_secs(30);
/// Opening the window checks again if the last look is older than this.
const STALE: Duration = Duration::from_secs(2 * 60);

#[derive(Clone, PartialEq, Debug, Default)]
pub enum Status {
    #[default]
    Idle,
    Checking,
    UpToDate,
    CheckFailed,
    Available(String),
    /// Percent downloaded.
    Downloading(u8),
    Installing,
    /// Installing this version didn't work.
    Failed(String),
}

impl Status {
    pub fn label(&self) -> String {
        match self {
            Status::Idle => "Check for updates".into(),
            Status::Checking => "Checking for updates…".into(),
            Status::UpToDate => "No updates · check again".into(),
            Status::CheckFailed => "Couldn't check for updates".into(),
            Status::Available(v) => format!("Update to {v} and restart"),
            Status::Downloading(percent) => format!("Downloading update… {percent}%"),
            Status::Installing => "Installing update…".into(),
            Status::Failed(_) => "Update failed · try again".into(),
        }
    }

    /// There is a newer version to move to.
    pub fn pending(&self) -> bool {
        matches!(
            self,
            Status::Available(_) | Status::Downloading(_) | Status::Installing | Status::Failed(_)
        )
    }
}

type Listener = Box<dyn Fn() + Send + Sync>;

static STATUS: Mutex<Status> = Mutex::new(Status::Idle);
static LISTENER: OnceLock<Listener> = OnceLock::new();
static CHECKED: Mutex<Option<Instant>> = Mutex::new(None);

pub fn status() -> Status {
    STATUS.lock().unwrap().clone()
}

fn set(status: Status) {
    *STATUS.lock().unwrap() = status;
    if let Some(listener) = LISTENER.get() {
        listener();
    }
}

/// Moves to `next` only from a state `from` accepts, so two clicks or a
/// background check can't start work on top of each other.
fn advance(from: impl Fn(&Status) -> bool, next: Status) -> Option<Status> {
    let previous = {
        let mut status = STATUS.lock().unwrap();
        if !from(&status) {
            return None;
        }
        std::mem::replace(&mut *status, next)
    };
    if let Some(listener) = LISTENER.get() {
        listener();
    }
    Some(previous)
}

/// Checks shortly after launch and then every so often, unless turned off.
pub fn start(engine: Arc<Engine>, on_change: impl Fn() + Send + Sync + 'static) {
    let _ = LISTENER.set(Box::new(on_change));
    thread::spawn(move || {
        thread::sleep(FIRST_CHECK);
        loop {
            if engine.settings().auto_update_check {
                check_now();
            }
            thread::sleep(if status() == Status::CheckFailed {
                RETRY
            } else {
                INTERVAL
            });
        }
    });
}

/// What the update row does: install what was found, or else look.
pub fn activate() {
    thread::spawn(|| match status() {
        Status::Available(version) | Status::Failed(version) => update_to(version),
        _ => check_now(),
    });
}

/// For when the window comes to the front.
pub fn check_if_stale() {
    let stale = CHECKED
        .lock()
        .unwrap()
        .is_none_or(|at| at.elapsed() > STALE);
    if stale {
        thread::spawn(check_now);
    }
}

pub fn open_release_notes() {
    let _ = Command::new("open")
        .arg(format!("{RELEASES}/latest"))
        .spawn();
}

fn check_now() {
    let idle = |s: &Status| {
        matches!(
            s,
            Status::Idle | Status::UpToDate | Status::CheckFailed | Status::Available(_)
        )
    };
    let Some(previous) = advance(idle, Status::Checking) else {
        return;
    };
    *CHECKED.lock().unwrap() = Some(Instant::now());
    set(match latest() {
        Ok(v) if is_newer(&v, env!("CARGO_PKG_VERSION")) => Status::Available(v),
        Ok(_) => Status::UpToDate,
        Err(e) => {
            eprintln!("clackski: update check failed: {e}");
            // Keep an offer already made.
            match previous {
                Status::Available(v) => Status::Available(v),
                _ => Status::CheckFailed,
            }
        }
    });
}

/// GitHub redirects `releases/latest` to the newest release's tag, which needs
/// no API key and has no rate limit to speak of.
fn latest() -> Result<String, String> {
    let url = run(curl()
        .args([
            "--max-time",
            "20",
            "-o",
            "/dev/null",
            "-w",
            "%{redirect_url}",
        ])
        .arg(format!("{RELEASES}/latest")))?;
    let version = url.rsplit_once("/tag/v").map(|(_, v)| v.trim());
    version
        .filter(|v| parse(v).is_some())
        .map(Into::into)
        .ok_or_else(|| format!("unexpected answer '{url}'"))
}

fn parse(version: &str) -> Option<[u32; 3]> {
    let mut parts = version.split('.').map(|p| p.parse().ok());
    let out = [parts.next()??, parts.next()??, parts.next()??];
    parts.next().is_none().then_some(out)
}

fn is_newer(candidate: &str, current: &str) -> bool {
    matches!((parse(candidate), parse(current)), (Some(a), Some(b)) if a > b)
}

fn update_to(version: String) {
    let ready = |s: &Status| matches!(s, Status::Available(_) | Status::Failed(_));
    if advance(ready, Status::Downloading(0)).is_none() {
        return;
    }
    let result = installed_app().and_then(|app| {
        install(&app, &version, env!("CARGO_PKG_VERSION"))?;
        relaunch(&app)
    });
    match result {
        Ok(()) => std::process::exit(0),
        Err(e) => {
            eprintln!("clackski: update failed: {e}");
            // Fall back to downloading by hand.
            open_release_notes();
            set(Status::Failed(version));
        }
    }
}

/// The app bundle this is running from, if it is one that can be replaced.
fn installed_app() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let app = exe.ancestors().nth(3).ok_or("not running from an app")?;
    if app.extension().is_none_or(|e| e != "app") {
        return Err("not running from an app".into());
    }
    // macOS runs a freshly downloaded app from a read-only copy.
    if app.to_string_lossy().contains("/AppTranslocation/") {
        return Err("move Clackski to Applications first".into());
    }
    Ok(app.into())
}

/// Downloads `version` and puts it where `app` is. The old app is only moved
/// once the new one has passed every check.
fn install(app: &Path, version: &str, current: &str) -> Result<(), String> {
    if !is_newer(version, current) {
        return Err(format!("{version} is not newer than {current}"));
    }
    let team = team_of(app)?;
    let work = config::data_dir().join("update");
    let _ = fs::remove_dir_all(&work);
    let mount = work.join("mount");
    fs::create_dir_all(&mount).map_err(|e| e.to_string())?;
    let dmg = work.join("Clackski.dmg");
    download(
        &format!("{RELEASES}/download/v{version}/Clackski.dmg"),
        &dmg,
    )?;

    set(Status::Installing);
    let staged = app.with_file_name(".Clackski.update.app");
    let _ = fs::remove_dir_all(&staged);
    run(Command::new("hdiutil")
        .args([
            "attach",
            "-nobrowse",
            "-readonly",
            "-noautoopen",
            "-mountpoint",
        ])
        .arg(&mount)
        .arg(&dmg))?;
    let copied = run(Command::new("ditto")
        .arg(mount.join("Clackski.app"))
        .arg(&staged));
    let _ = run(Command::new("hdiutil").arg("detach").arg(&mount));
    // The copy is what gets checked, so it can't change between check and use.
    let result = copied
        .and_then(|_| verify(&staged, &team, version))
        .and_then(|()| swap(&staged, app));
    let _ = fs::remove_dir_all(&staged);
    let _ = fs::remove_dir_all(&work);
    result
}

fn download(url: &str, to: &Path) -> Result<(), String> {
    // Only used for the percentage, so failing to get it is fine.
    let total = run(curl().args(["-I", "-L", "--max-time", "20"]).arg(url))
        .ok()
        .and_then(|headers| content_length(&headers));
    let mut child = curl()
        .args(["-L", "--max-time", "600", "-o"])
        .arg(to)
        .arg(url)
        .spawn()
        .map_err(|e| e.to_string())?;
    loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            return status
                .success()
                .then_some(())
                .ok_or_else(|| format!("download failed ({status})"));
        }
        if let (Some(total), Ok(file)) = (total.filter(|t| *t > 0), fs::metadata(to)) {
            set(Status::Downloading(
                (file.len() * 100 / total).min(100) as u8
            ));
        }
        thread::sleep(Duration::from_millis(200));
    }
}

/// The last one wins: earlier ones belong to redirects.
fn content_length(headers: &str) -> Option<u64> {
    headers
        .lines()
        .filter_map(|line| line.split_once(':'))
        .filter(|(name, _)| name.eq_ignore_ascii_case("content-length"))
        .filter_map(|(_, value)| value.trim().parse().ok())
        .next_back()
}

/// The Apple developer team that signed the running app.
fn team_of(app: &Path) -> Result<String, String> {
    let out = Command::new("codesign")
        .args(["-dv", "--verbose=2"])
        .arg(app)
        .output()
        .map_err(|e| e.to_string())?;
    String::from_utf8_lossy(&out.stderr)
        .lines()
        .find_map(|l| l.strip_prefix("TeamIdentifier="))
        .filter(|t| !t.is_empty() && t.bytes().all(|b| b.is_ascii_alphanumeric()))
        .map(Into::into)
        .ok_or_else(|| "this copy isn't signed, so an update can't be checked".into())
}

/// The new app must be Clackski, signed by the same team, notarized, and the
/// version that was offered.
fn verify(app: &Path, team: &str, version: &str) -> Result<(), String> {
    let requirement = format!(
        "-R=anchor apple generic and identifier \"com.clackski.app\" \
         and certificate leaf[subject.OU] = \"{team}\""
    );
    run(Command::new("codesign")
        .args(["--verify", "--deep", "--strict", &requirement])
        .arg(app))?;
    run(Command::new("spctl")
        .args(["--assess", "--type", "execute"])
        .arg(app))?;
    let found = run(Command::new("defaults")
        .arg("read")
        .arg(app.join("Contents/Info"))
        .arg("CFBundleShortVersionString"))?;
    (found.trim() == version)
        .then_some(())
        .ok_or_else(|| format!("expected version {version}, found {}", found.trim()))
}

fn swap(staged: &Path, app: &Path) -> Result<(), String> {
    let old = app.with_file_name(".Clackski.old.app");
    let _ = fs::remove_dir_all(&old);
    fs::rename(app, &old).map_err(|e| format!("can't replace the app: {e}"))?;
    if let Err(e) = fs::rename(staged, app) {
        let _ = fs::rename(&old, app);
        return Err(format!("can't replace the app: {e}"));
    }
    let _ = fs::remove_dir_all(&old);
    Ok(())
}

/// Opens the app again once this process has gone and let go of its lock.
fn relaunch(app: &Path) -> Result<(), String> {
    Command::new("/bin/sh")
        .args([
            "-c",
            "while kill -0 \"$1\" 2>/dev/null; do sleep 0.2; done; open -n \"$2\"",
            "sh",
        ])
        .arg(std::process::id().to_string())
        .arg(app)
        // Its own group, so launchd doesn't end it along with a login item.
        .process_group(0)
        .spawn()
        .map(drop)
        .map_err(|e| e.to_string())
}

fn curl() -> Command {
    let mut command = Command::new("/usr/bin/curl");
    command.args(["-sS", "-f", "--proto", "=https", "--proto-redir", "=https"]);
    command
}

/// Runs to completion and returns what it printed.
fn run(command: &mut Command) -> Result<String, String> {
    let out = command
        .stdin(Stdio::null())
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        let name = command.get_program().to_string_lossy().into_owned();
        let error = String::from_utf8_lossy(&out.stderr);
        return Err(format!("{name}: {}", error.trim()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions_by_number() {
        assert!(is_newer("0.2.0", "0.1.0"));
        assert!(is_newer("0.10.0", "0.9.9"));
        assert!(!is_newer("0.1.0", "0.1.0"));
        assert!(!is_newer("0.1.0", "0.2.0"));
        assert!(!is_newer("0.2", "0.1.0"));
        assert!(!is_newer("../evil", "0.1.0"));
    }

    #[test]
    fn takes_the_length_after_redirects() {
        let headers = "content-length: 0\r\n\r\nContent-Length: 1234\r\n";
        assert_eq!(content_length(headers), Some(1234));
    }
}
