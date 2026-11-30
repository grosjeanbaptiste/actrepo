//! Launch test of a dmg before its release: mount it, run its app with `ACT_SMOKE=1` under a
//! timeout, detach it whatever happened. Any non-zero end stops the release: the app's own verdict
//! (boot failure, uncaught error), a native crash (signal) or a hang (killed by `perl`'s alarm).
use super::ctx::Ctx;
use super::tool::{Call, plain};
use anyhow::{Context, Result, bail};
use std::fs;
use std::path::{Path, PathBuf};

/// Seconds the app gets to boot and stay up, unless `BREW_SMOKE_TIMEOUT` says otherwise.
const DEFAULT_TIMEOUT: &str = "180";

/// Where the dmg is mounted: next to it, so two dmgs never share a mount point.
pub fn mount_point(dmg: &Path) -> PathBuf {
    dmg.with_extension("mount")
}

/// Mounts `dmg`, launches its app, detaches it; the launch's failure wins over the detach's.
pub fn launch_test(c: &Ctx, dmg: &Path) -> Result<()> {
    let mount = mount_point(dmg);
    fs::create_dir_all(&mount).with_context(|| format!("creating {}", mount.display()))?;
    let (m, d) = (mount.display().to_string(), dmg.display().to_string());
    let attach = [
        "attach",
        "-nobrowse",
        "-readonly",
        "-noautoopen",
        "-mountpoint",
        &m,
        &d,
    ]
    .map(String::from);
    c.tool
        .run(&plain("hdiutil", &attach))
        .context("mounting the dmg for its launch test")?;
    let launched = launch(c, &mount);
    let detach = ["detach", &m, "-force"].map(String::from);
    let detached = c.tool.run(&plain("hdiutil", &detach));
    launched?;
    detached.context("detaching the dmg after its launch test")
}

fn launch(c: &Ctx, mount: &Path) -> Result<()> {
    let app = app_in(mount)?;
    let plist = app.join("Contents/Info.plist").display().to_string();
    let args = ["-extract", "CFBundleExecutable", "raw", "-o", "-", &plist].map(String::from);
    let exe = c
        .tool
        .capture(&plain("plutil", &args))?
        .with_context(|| format!("no CFBundleExecutable in {plist}."))?;
    let exe = app.join("Contents/MacOS").join(exe).display().to_string();
    let timeout = c
        .vars
        .var("BREW_SMOKE_TIMEOUT")
        .unwrap_or_else(|| DEFAULT_TIMEOUT.into());
    let args = ["-e", "alarm shift; exec @ARGV", &timeout, &exe].map(String::from);
    let env = [("ACT_SMOKE".to_string(), "1".to_string())];
    c.tool
        .run(&Call {
            env: &env,
            ..plain("perl", &args)
        })
        .with_context(|| {
            format!("the app failed its launch test (ACT_SMOKE=1, {timeout} s): nothing released")
        })
}

/// The one `.app` at the top of the mounted dmg.
fn app_in(mount: &Path) -> Result<PathBuf> {
    let entries = fs::read_dir(mount).with_context(|| format!("reading {}", mount.display()))?;
    for entry in entries {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == "app") {
            return Ok(path);
        }
    }
    bail!("no .app in the dmg mounted at {}.", mount.display())
}
