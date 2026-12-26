//! sigmaos-kernel-vanilla — vanilla upstream-compatible kernel
//! profile CLI.
//!
//! Commands:
//!   params <root> [--rw|--ro] [--extra K=V]...   print kernel cmdline
//!   plan <root> [--rw|--ro] [--extra K=V]...     print install plan
//!   hooks                                    print mkinitcpio hooks
//!   conf                                     print /etc/mkinitcpio.conf HOOKS line
//!   packages                                 print pacman package list
//!   meta                                     print profile metadata
//!   demo                                     full plan for a sample root
//!
//! With no arguments, prints the SigmaOS identity banner and usage.

use sigmaos_kernel_vanilla_lib::profile::{self, InstallStep, KernelParams};
use std::process::ExitCode;

const BANNER: &str = "SigmaOS-kernel-vanilla — vanilla upstream-compatible kernel meta-component";
const USAGE: &str = "usage: sigmaos-kernel-vanilla <command> [args]\n\
commands:\n\
  params <root> [--rw|--ro] [--extra K=V]...   print kernel cmdline (rw default)\n\
  plan <root> [--rw|--ro] [--extra K=V]...     print install plan\n\
  hooks                                    print mkinitcpio hook list\n\
  conf                                     print /etc/mkinitcpio.conf HOOKS line\n\
  packages                                 print pacman package list\n\
  meta                                     print profile metadata\n\
  demo                                     full plan for a sample root\n\
  -h|--help                                show this help\n\
  -V|--version                             print version";

fn parse_args(args: &[String]) -> Result<(String, bool, Vec<String>), String> {
    let root = args.first().ok_or("missing root device spec")?.clone();
    let mut rw = true; // Arch/SigmaOS defaults to rw
    let mut extra = Vec::new();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--rw" => rw = true,
            "--ro" => rw = false,
            "--extra" => {
                let v = args.get(i + 1).ok_or("--extra needs K=V")?;
                extra.push(v.clone());
                i += 1;
            }
            other => return Err(format!("unknown arg: {other}")),
        }
        i += 1;
    }
    Ok((root, rw, extra))
}

fn params_from(args: &[String]) -> Result<KernelParams, String> {
    let (root, rw, extra) = parse_args(args)?;
    profile::kernel_params(&root, rw, extra).map_err(|e| e.to_string())
}

fn hooks_vec() -> Vec<String> {
    profile::MKINITCPIO_HOOKS
        .iter()
        .map(|s| s.to_string())
        .collect()
}

fn print_plan(p: &KernelParams) {
    for step in profile::install_plan(p, &hooks_vec()) {
        match step {
            InstallStep::PacmanInstall { packages } => {
                println!("{}", profile::render_pacman_step(&packages));
            }
            InstallStep::WriteMkinitcpioConf { .. } => {
                println!("# write /etc/mkinitcpio.conf:");
                print!("{}", profile::render_mkinitcpio_hooks(&hooks_vec()));
            }
            InstallStep::MkinitcpioAll => println!("mkinitcpio -P"),
            InstallStep::GrubMkconfig => {
                println!("grub-mkconfig -o /boot/grub/grub.cfg")
            }
            InstallStep::BootloaderEntry { cmdline } => {
                println!("# bootloader entry cmdline: {cmdline}");
            }
        }
    }
}

fn run(args: &[String]) -> Result<String, String> {
    let Some(cmd) = args.first().map(String::as_str) else {
        return Ok(format!("{BANNER}\n{USAGE}"));
    };
    let rest = &args[1..];
    match cmd {
        "-h" | "--help" => Ok(format!("{BANNER}\n{USAGE}")),
        "-V" | "--version" => Ok(format!(
            "sigmaos-kernel-vanilla {}",
            env!("CARGO_PKG_VERSION")
        )),
        "params" => Ok(params_from(rest)?.cmdline()),
        "plan" => {
            let p = params_from(rest)?;
            print_plan(&p);
            Ok(String::new())
        }
        "hooks" => Ok(profile::MKINITCPIO_HOOKS.join(" ")),
        "conf" => Ok(profile::render_mkinitcpio_hooks(&hooks_vec())),
        "packages" => Ok(profile::VANILLA_KERNEL_PACKAGES.join(" ")),
        "meta" => Ok(
            "suite=vanilla\ninitramfs=mkinitcpio\npackage=linux\ndefault-cmdline=rw quiet splash"
                .to_string(),
        ),
        "demo" => {
            let p = profile::kernel_params(
                "UUID=1234-ABCD",
                true,
                profile::DEFAULT_EXTRA
                    .iter()
                    .map(|s| s.to_string())
                    .collect(),
            )
            .map_err(|e| e.to_string())?;
            let mut out = format!("cmdline: {}\n\n", p.cmdline());
            print_plan(&p);
            out.push_str("\n# (plan printed above)");
            Ok(out)
        }
        other => Err(format!("unknown command: {other}\n{USAGE}")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(out) => {
            if !out.is_empty() {
                println!("{out}");
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
