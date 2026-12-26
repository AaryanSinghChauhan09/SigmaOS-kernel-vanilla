# SigmaOS-kernel-vanilla

Vanilla upstream-compatible kernel meta-component for SigmaOS.
The profile models the pacman/mkinitcpio bring-up: package selection
(`linux`, `linux-firmware`, `linux-headers`, `mkinitcpio`, `grub`,
`efibootmgr`), the `/etc/mkinitcpio.conf` `HOOKS` line, kernel
command-line construction (`rw` default, matching the shipped
`kernel.params`), and an ordered install plan. Mechanism layer only —
it emits plans and commands; it does not run pacman or mkinitcpio.

The real kernel work lives in
[SigmaOS-kernel](https://github.com/AaryanSinghChauhan09/SigmaOS-kernel)
(build) and
[SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO)
(image assembly). This repo provides the vanilla distro-compat profile.

## CLI

`sigmaos-kernel-vanilla params|plan <root> [--rw|--ro] [--extra K=V]... |
hooks|conf|packages|meta|demo | --version`

## Library

- `profile::kernel_params` — validated `KernelParams` → cmdline
- `profile::install_plan` — ordered `InstallStep`s (pacman, mkinitcpio
  conf, mkinitcpio -P, grub-mkconfig, bootloader entry)
- `profile::{MKINITCPIO_HOOKS,VANILLA_KERNEL_PACKAGES}` — hook and
  package sets

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

Part of the SigmaOS multi-repository component ecosystem.

## What's next

- Declared next milestone: Integration with system profile
- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-kernel](https://github.com/AaryanSinghChauhan09/SigmaOS-kernel) — Kernel interface for SigmaOS userspace — read-only inspection: release/version, boot cmdline, loaded modules, sysctl params, feature probes (namespaces, cgroups, eBPF, io_uring, LSM)
- [SigmaOS-system-profile](https://github.com/AaryanSinghChauhan09/SigmaOS-system-profile) — system profiles
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers
