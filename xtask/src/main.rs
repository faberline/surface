//! Repository tasks for Surface.
//!
//! `cargo xtask web build <app>` builds a browser package. `web dev`
//! rebuilds on change and reloads the page. `web serve` serves a built
//! package with the headers a static host should send. `web e2e` builds
//! every test input and runs the browser and bridge end-to-end tests.
//! `provenance` checks docs/provenance.json.

mod apps;
mod coverage;
mod dev;
mod e2e;
mod manifest;
mod material_css;
mod provenance;
mod serve;
mod tools;
mod web_build;
mod workspace;

use anyhow::{bail, Context, Result};
use std::path::PathBuf;

use crate::apps::App;
use crate::serve::ServeOptions;
use crate::web_build::{BuildOptions, Profile};
use crate::workspace::Workspace;

const USAGE: &str = "\
Usage:
  cargo xtask web build <app> [--release | --dev] [--features <list>] [--no-default-features]
                              [--out <dir>] [--no-compress]
  cargo xtask web dev <app> [--features <list>] [--host <addr>] [--port <n>] [--isolate]
  cargo xtask web serve <app> [--release | --dev] [--dir <dir>] [--host <addr>] [--port <n>] [--isolate]
  cargo xtask web apps
  cargo xtask web e2e [--no-build] [surface-e2e args...]
  cargo xtask provenance
  cargo xtask coverage
  cargo xtask material-css [--check]

Apps: showcase, material-gallery.

build   Release by default (--release says so explicitly): the wasm-release profile, wasm-opt, and
        .br/.gz sidecars. --dev uses the dev profile without wasm-opt.
        Output: target/web/<release|dev>/<app>/. --no-default-features on showcase leaves
        out the bundled fonts.
dev     Builds with --dev, serves it, rebuilds on source changes and
        reloads the page. A failed rebuild keeps the last good build.
serve   Serves a built package. Hashed files are cached as immutable.
        --isolate adds COOP/COEP headers for cross-origin isolation.
e2e     Builds both release packages, the devtools gallery (web and native),
        the compact example and jet-bridge, then runs surface-e2e. Other
        arguments go to surface-e2e; `--help` lists them.
coverage
        Checks docs/material-coverage.json: status per track, evidence files and pinned links.
provenance
        Checks docs/provenance.json against the imported Core files and
        the pinned fonts, after a self-test on a temporary tree.
material-css
        Generates `tokens.css` and `surface-material.css` in
        `crates/surface-material-html/assets/css/` from `surface-material-tokens`.
        Pass `--check` to verify files are up to date without writing.
";

fn main() {
    if let Err(error) = run(std::env::args().skip(1).collect()) {
        eprintln!("error: {error:#}");
        std::process::exit(1);
    }
}

fn run(args: Vec<String>) -> Result<()> {
    let mut args = args.into_iter();
    match args.next().as_deref() {
        Some("web") => match args.next().as_deref() {
            Some("e2e") => e2e::run(&Workspace::locate()?, args.collect()),
            Some(command) => web(command, args.collect()),
            None => {
                print!("{USAGE}");
                Ok(())
            }
        },
        Some("provenance") if args.next().is_none() => provenance::run(&Workspace::locate()?),
        Some("coverage") if args.next().is_none() => coverage::run(&Workspace::locate()?),
        Some("material-css") => material_css::run(&Workspace::locate()?, args.collect()),
        None | Some("help" | "--help" | "-h") => {
            print!("{USAGE}");
            Ok(())
        }
        Some(other) => bail!("unknown task `{other}`\n\n{USAGE}"),
    }
}

fn web(command: &str, args: Vec<String>) -> Result<()> {
    let ws = Workspace::locate()?;
    if command == "apps" {
        for app in apps::ALL {
            println!("{:<18} {}", app.name, app.package);
        }
        return Ok(());
    }
    if !matches!(command, "build" | "dev" | "serve") {
        bail!("unknown web command `{command}`\n\n{USAGE}");
    }
    let flags = Flags::parse(args)?;
    let app = flags
        .app
        .context("missing <app>; run `cargo xtask web apps`")?;
    match command {
        "build" => {
            flags.reject(&["--host", "--port", "--isolate", "--dir"])?;
            let profile = flags.profile();
            let out = flags
                .out
                .clone()
                .unwrap_or_else(|| ws.web_dir(profile, app));
            let options = BuildOptions {
                app,
                profile,
                features: flags.features.clone(),
                no_default_features: flags.no_default_features,
                out,
                compress: profile == Profile::Release && !flags.no_compress,
            };
            let report = web_build::build(&ws, &options)?;
            report.print();
            Ok(())
        }
        "dev" => {
            flags.reject(&[
                "--dev",
                "--release",
                "--out",
                "--dir",
                "--no-compress",
                "--no-default-features",
            ])?;
            dev::run(
                &ws,
                app,
                flags.features.clone(),
                flags.serve_options(ws.web_dir(Profile::Dev, app))?,
            )
        }
        _ => {
            flags.reject(&[
                "--features",
                "--out",
                "--no-compress",
                "--no-default-features",
            ])?;
            let root = flags
                .dir
                .clone()
                .unwrap_or_else(|| ws.web_dir(flags.profile(), app));
            if !root.join("index.html").is_file() {
                bail!(
                    "{} has no index.html; run `cargo xtask web build {}{}` first",
                    root.display(),
                    app.name,
                    if flags.dev { " --dev" } else { "" }
                );
            }
            serve::serve(flags.serve_options(root)?, None)
        }
    }
}

/// Parsed command-line flags. Each command rejects the ones it does not use.
#[derive(Default)]
struct Flags {
    app: Option<&'static App>,
    dev: bool,
    release: bool,
    features: Vec<String>,
    no_default_features: bool,
    out: Option<PathBuf>,
    dir: Option<PathBuf>,
    host: Option<String>,
    port: Option<u16>,
    isolate: bool,
    no_compress: bool,
    seen: Vec<String>,
}

impl Flags {
    fn parse(args: Vec<String>) -> Result<Self> {
        let mut flags = Flags::default();
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            let (name, inline) = match arg.split_once('=') {
                Some((name, value)) if name.starts_with("--") => {
                    (name.to_string(), Some(value.to_string()))
                }
                _ => (arg.clone(), None),
            };
            let mut value = |name: &str| -> Result<String> {
                inline
                    .clone()
                    .or_else(|| args.next())
                    .with_context(|| format!("{name} needs a value"))
            };
            match name.as_str() {
                "--dev" => flags.dev = true,
                "--release" => flags.release = true,
                "--isolate" => flags.isolate = true,
                "--no-compress" => flags.no_compress = true,
                "--no-default-features" => flags.no_default_features = true,
                "--features" | "-F" => flags.features.extend(
                    value(&name)?
                        .split([',', ' '])
                        .filter(|feature| !feature.is_empty())
                        .map(str::to_string),
                ),
                "--out" => flags.out = Some(PathBuf::from(value(&name)?)),
                "--dir" => flags.dir = Some(PathBuf::from(value(&name)?)),
                "--host" => flags.host = Some(value(&name)?),
                "--port" => {
                    let raw = value(&name)?;
                    flags.port = Some(raw.parse().with_context(|| format!("bad port `{raw}`"))?);
                }
                other if other.starts_with('-') => bail!("unknown flag `{other}`\n\n{USAGE}"),
                other => {
                    if flags.app.is_some() {
                        bail!("unexpected argument `{other}`");
                    }
                    flags.app = Some(apps::find(other)?);
                    continue;
                }
            }
            flags.seen.push(name);
        }
        if flags.dev && flags.release {
            bail!("--dev and --release cannot be used together");
        }
        Ok(flags)
    }

    fn reject(&self, unsupported: &[&str]) -> Result<()> {
        match self
            .seen
            .iter()
            .find(|flag| unsupported.contains(&flag.as_str()))
        {
            Some(flag) => bail!("`{flag}` does not apply to this command"),
            None => Ok(()),
        }
    }

    fn profile(&self) -> Profile {
        if self.dev {
            Profile::Dev
        } else {
            Profile::Release
        }
    }

    fn serve_options(&self, root: PathBuf) -> Result<ServeOptions> {
        Ok(ServeOptions {
            root,
            host: self.host.clone().unwrap_or_else(|| "127.0.0.1".into()),
            port: self.port.unwrap_or(8080),
            isolate: self.isolate,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Flags> {
        Flags::parse(args.iter().map(|arg| arg.to_string()).collect())
    }

    #[test]
    fn flags_accept_both_value_forms_and_split_features() {
        let flags = parse(&[
            "material-gallery",
            "--features=devtools",
            "--port",
            "0",
            "-F",
            "a,b",
        ])
        .unwrap();
        assert_eq!(flags.app.unwrap().package, "surface-material-gallery");
        assert_eq!(flags.features, ["devtools", "a", "b"]);
        assert_eq!(flags.port, Some(0));
        assert_eq!(flags.profile(), Profile::Release);
    }

    #[test]
    fn flags_reject_unknown_apps_flags_and_misplaced_flags() {
        assert!(parse(&["nope"]).is_err());
        assert!(parse(&["showcase", "--fast"]).is_err());
        assert!(parse(&["showcase", "--port"]).is_err());
        let flags = parse(&["showcase", "--isolate"]).unwrap();
        assert!(flags.reject(&["--isolate"]).is_err());
        assert!(flags.reject(&["--dev"]).is_ok());
        assert!(parse(&["showcase", "--dev", "--release"]).is_err());
        let release = parse(&["showcase", "--release"]).unwrap();
        assert_eq!(release.profile(), Profile::Release);
        assert_eq!(
            parse(&["showcase", "--dev"]).unwrap().profile(),
            Profile::Dev
        );
    }
}
