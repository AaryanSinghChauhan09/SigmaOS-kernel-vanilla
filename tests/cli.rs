// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use std::process::Command;

#[test]
fn cli_exits_zero_and_prints_sigmaos_identity() {
    // Arrange
    let bin = env!("CARGO_BIN_EXE_sigmaos-kernel-vanilla");

    // Act
    let out = Command::new(bin).output().expect("spawn");

    // Assert
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("SigmaOS"), "stdout={stdout}");
}

#[test]
fn cli_meta_params_plan_and_rejects_unknown() {
    // Arrange
    let bin = env!("CARGO_BIN_EXE_sigmaos-kernel-vanilla");

    // Act
    let meta = Command::new(bin).arg("meta").output().expect("meta");
    let params = Command::new(bin)
        .args(["params", "UUID=demo-1", "--extra", "quiet"])
        .output()
        .expect("params");
    let plan = Command::new(bin)
        .args(["plan", "UUID=demo-1"])
        .output()
        .expect("plan");
    let bad = Command::new(bin).arg("bogus").output().expect("bad");

    // Assert
    let meta_out = String::from_utf8_lossy(&meta.stdout);
    assert!(meta.status.success());
    assert!(meta_out.contains("suite=vanilla"));
    assert!(meta_out.contains("initramfs=mkinitcpio"));
    assert!(params.status.success());
    // vanilla defaults to rw, matching shipped kernel.params
    assert_eq!(
        String::from_utf8_lossy(&params.stdout).trim(),
        "root=UUID=demo-1 rw quiet"
    );
    assert!(plan.status.success());
    let plan_out = String::from_utf8_lossy(&plan.stdout);
    assert!(plan_out.contains("pacman -S --needed linux"));
    assert!(plan_out.contains("mkinitcpio -P"));
    assert!(!bad.status.success());
}
