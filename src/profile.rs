//! Vanilla upstream-compatible kernel profile.
//!
//! Models the SigmaOS-native kernel bring-up on the pacman/mkinitcpio
//! stack: package selection (`linux`, `linux-firmware`,
//! `linux-headers`, `mkinitcpio`, `grub`, `efibootmgr`), the
//! `/etc/mkinitcpio.conf` `HOOKS` line, kernel command-line
//! construction, and an ordered install plan. Mechanism layer only —
//! emits plans/commands, does not run pacman or mkinitcpio.

use serde::{Deserialize, Serialize};

/// Packages the vanilla kernel profile installs (ordered).
pub const VANILLA_KERNEL_PACKAGES: &[&str] = &[
    "linux",
    "linux-firmware",
    "linux-headers",
    "mkinitcpio",
    "grub",
    "efibootmgr",
];

/// mkinitcpio hooks for the vanilla profile (Arch/SigmaOS default
/// order: udev early, autodetect, microcode, modconf, block,
/// filesystems, fsck last).
pub const MKINITCPIO_HOOKS: &[&str] = &[
    "base",
    "udev",
    "autodetect",
    "microcode",
    "modconf",
    "block",
    "filesystems",
    "fsck",
];

/// Extra default cmdline parameters shipped in `kernel.params`
/// (`quiet splash`); `rw` is the Arch/SigmaOS default and is modeled
/// by `KernelParams::rw`.
pub const DEFAULT_EXTRA: &[&str] = &["quiet", "splash"];

/// Kernel command-line parameters for a vanilla install.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KernelParams {
    /// Root device spec (`UUID=...`, `/dev/sda2`, `PARTUUID=...`).
    pub root: String,
    /// Read-write root (Arch/SigmaOS default; `ro` is the exception).
    pub rw: bool,
    /// Extra parameters appended verbatim.
    pub extra: Vec<String>,
}

impl KernelParams {
    /// Build the cmdline string.
    pub fn cmdline(&self) -> String {
        let mut parts = vec![format!("root={}", self.root)];
        parts.push(if self.rw {
            "rw".to_string()
        } else {
            "ro".to_string()
        });
        parts.extend(self.extra.iter().cloned());
        parts.join(" ")
    }
}

/// Ordered install-plan step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum InstallStep {
    /// `pacman -S --needed <pkgs...>`
    PacmanInstall {
        /// Packages to install.
        packages: Vec<String>,
    },
    /// Write `/etc/mkinitcpio.conf` `HOOKS=`.
    WriteMkinitcpioConf {
        /// Hook names in order.
        hooks: Vec<String>,
    },
    /// `mkinitcpio -P` (regenerate all initramfs images).
    MkinitcpioAll,
    /// `grub-mkconfig -o /boot/grub/grub.cfg`.
    GrubMkconfig,
    /// Bootloader entry cmdline hint.
    BootloaderEntry {
        /// Kernel command line for the boot entry.
        cmdline: String,
    },
}

/// Errors from profile validation.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ProfileError {
    /// Root spec is empty.
    #[error("root device spec is empty")]
    EmptyRoot,
    /// Root spec contains whitespace.
    #[error("root device spec contains whitespace: {0}")]
    BadRoot(String),
    /// An extra cmdline param contains whitespace.
    #[error("extra param contains whitespace: {0}")]
    BadExtra(String),
}

/// Validate and build kernel params. Vanilla defaults to `rw`.
pub fn kernel_params(
    root: &str,
    rw: bool,
    extra: Vec<String>,
) -> Result<KernelParams, ProfileError> {
    if root.trim().is_empty() {
        return Err(ProfileError::EmptyRoot);
    }
    if root.chars().any(char::is_whitespace) {
        return Err(ProfileError::BadRoot(root.to_string()));
    }
    for e in &extra {
        if e.chars().any(char::is_whitespace) {
            return Err(ProfileError::BadExtra(e.clone()));
        }
    }
    Ok(KernelParams {
        root: root.to_string(),
        rw,
        extra,
    })
}

/// Build the ordered install plan.
pub fn install_plan(params: &KernelParams, hooks: &[String]) -> Vec<InstallStep> {
    vec![
        InstallStep::PacmanInstall {
            packages: VANILLA_KERNEL_PACKAGES
                .iter()
                .map(|s| s.to_string())
                .collect(),
        },
        InstallStep::WriteMkinitcpioConf {
            hooks: hooks.to_vec(),
        },
        InstallStep::MkinitcpioAll,
        InstallStep::GrubMkconfig,
        InstallStep::BootloaderEntry {
            cmdline: params.cmdline(),
        },
    ]
}

/// Render the `HOOKS=(...)` line for `/etc/mkinitcpio.conf`.
pub fn render_mkinitcpio_hooks(hooks: &[String]) -> String {
    format!("HOOKS=({})\n", hooks.join(" "))
}

/// Render the pacman install command for a step.
pub fn render_pacman_step(packages: &[String]) -> String {
    format!("pacman -S --needed {}", packages.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cmdline_rw_default_with_shipped_extras() {
        let p = kernel_params(
            "UUID=abcd-1234",
            true,
            DEFAULT_EXTRA.iter().map(|s| s.to_string()).collect(),
        )
        .unwrap();
        assert_eq!(p.cmdline(), "root=UUID=abcd-1234 rw quiet splash");
    }

    #[test]
    fn cmdline_ro_override() {
        let p = kernel_params("UUID=x", false, vec![]).unwrap();
        assert_eq!(p.cmdline(), "root=UUID=x ro");
    }

    #[test]
    fn param_validation() {
        assert!(matches!(
            kernel_params("", true, vec![]),
            Err(ProfileError::EmptyRoot)
        ));
        assert!(matches!(
            kernel_params("UUID=has space", true, vec![]),
            Err(ProfileError::BadRoot(_))
        ));
        assert!(matches!(
            kernel_params("UUID=x", true, vec!["bad param".into()]),
            Err(ProfileError::BadExtra(_))
        ));
    }

    #[test]
    fn install_plan_order() {
        let p = kernel_params("UUID=x", true, vec![]).unwrap();
        let plan = install_plan(&p, &["base".into()]);
        assert_eq!(plan.len(), 5);
        assert!(matches!(plan[0], InstallStep::PacmanInstall { .. }));
        assert!(matches!(plan[2], InstallStep::MkinitcpioAll));
        assert!(matches!(plan[4], InstallStep::BootloaderEntry { .. }));
    }

    #[test]
    fn hooks_render() {
        let text = render_mkinitcpio_hooks(&["base".into(), "udev".into()]);
        assert_eq!(text, "HOOKS=(base udev)\n");
    }

    #[test]
    fn hooks_cover_boot_essentials() {
        for h in ["base", "udev", "autodetect", "block", "filesystems", "fsck"] {
            assert!(MKINITCPIO_HOOKS.contains(&h), "missing {h}");
        }
    }

    #[test]
    fn packages_include_kernel_firmware_initramfs() {
        for p in [
            "linux",
            "linux-firmware",
            "linux-headers",
            "mkinitcpio",
            "grub",
        ] {
            assert!(VANILLA_KERNEL_PACKAGES.contains(&p), "missing {p}");
        }
    }
}
