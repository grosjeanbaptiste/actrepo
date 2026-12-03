//! `deploy ... web` of an app with an `actdevice.toml` (port of melos_apps
//! `acteble_publish_web.sh` and `build_web.sh`): its prepare steps (the wasm assets), the
//! release build with the store values, the folders the manifest includes, then Cloudflare Pages.
use super::ctx::Ctx;
use super::native::{Machine, in_root, store_args};
use super::target::{Env, Target};
use super::tool::{Call, plain};
use super::web;
use actdevice::device::Platform;
use actdevice::manifest::load;
use actdevice::prepare::Prepared;
use anyhow::{Context, Result, anyhow, bail};

/// Publishes the web app in `c.root`; `project` (the command line's) wins over the manifest's.
pub fn deploy(c: &mut Ctx, project: Option<&str>, dry_run: bool) -> Result<()> {
    // asked first: the build takes minutes and would be thrown away
    if !c.tool.on_path("wrangler") {
        bail!("wrangler not found\nInstall it with: dotfiles add --manager npm wrangler");
    }
    let world = Machine(c.vars);
    let manifest = load(c.root, &world)
        .map_err(|e| anyhow!("{e}"))?
        .unwrap_or_default();
    let steps = manifest
        .prepare(Platform::Web, c.root, &world)
        .map_err(|e| anyhow!("{e}"))?;
    let bundle = c.root.join("build/web");
    let name = project
        .or(manifest.web.project.as_deref())
        .map(String::from)
        .unwrap_or_else(|| folder_name(c));
    let branch = match (c.env, &manifest.web.test_branch) {
        (Env::Test, Some(branch)) => branch.clone(),
        _ => web::branch(c.env, c.root, c.tool)?,
    };
    let wrangler = web::wrangler_args(&bundle, &name, &branch);
    if dry_run {
        let mut plan: Vec<String> = steps
            .iter()
            .map(|s| format!("{} {}", s.command.program, s.command.args.join(" ")))
            .collect();
        plan.push(format!(
            "flutter build web --release (cwd {})",
            c.root.display()
        ));
        plan.extend(
            manifest
                .web
                .include
                .iter()
                .map(|i| format!("cp -R {} build/web/", i.display())),
        );
        plan.push(format!("wrangler {}", wrangler.join(" ")));
        return writeln!(c.out, "{}", plan.join("\n")).context("writing the plan");
    }
    for step in &steps {
        prepare(c, step)?;
    }
    let store = store_args(c, Target::Web)?;
    let mut args = vec!["build", "web", "--release"];
    args.extend(store.iter().map(String::as_str));
    in_root(c, "flutter", &args)?;
    if !bundle.is_dir() {
        bail!(
            "no web bundle at {} after the build: nothing deployed",
            bundle.display()
        );
    }
    for include in &manifest.web.include {
        let from = c.root.join(include);
        if !from.is_dir() {
            bail!("no folder {} to include: nothing deployed", from.display());
        }
        let cp = [
            "-R".to_string(),
            from.display().to_string(),
            format!("{}/", bundle.display()),
        ];
        c.tool.run(&plain("cp", &cp))?;
    }
    c.tool.run(&plain("wrangler", &wrangler))
}

fn folder_name(c: &Ctx) -> String {
    c.root
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Runs one prepare step; its failure stops the publish unless the step says it may.
fn prepare(c: &mut Ctx, step: &Prepared) -> Result<()> {
    let cmd = &step.command;
    let Err(e) = c.tool.run(&Call {
        cwd: Some(&cmd.cwd),
        ..plain(&cmd.program, &cmd.args)
    }) else {
        return Ok(());
    };
    let kept = step.keeps.as_ref().filter(|k| k.is_file());
    if !step.optional && kept.is_none() {
        return Err(e.context(format!("{} failed: nothing built", cmd.program)));
    }
    let why = match kept {
        Some(k) => format!("{} is there from before: using it", k.display()),
        None => "the build goes on without it".into(),
    };
    writeln!(c.err, "warn: {} failed ({e:#}); {why}", cmd.program).context("writing a warning")
}

#[cfg(test)]
mod tests {
    include!("web_app_tests.rs");
}
