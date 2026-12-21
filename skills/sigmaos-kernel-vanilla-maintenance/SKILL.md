---
name: sigmaos-kernel-vanilla-maintenance
description: Maintenance rules, current status, competitor gap analysis, and verification gates for SigmaOS-kernel-vanilla.
---

# SigmaOS-kernel-vanilla — Component Maintenance Skill

Use this skill whenever modifying `SigmaOS-kernel-vanilla` code, tests, manifests, or documentation.

## 1. Component Identity

| Field | Value |
|-------|-------|
| **Name** | `SigmaOS-kernel-vanilla` |
| **Kebab** | `kernel-vanilla` |
| **Description** | SigmaOS kernel meta‑component for SigmaOS. Installs linux from the SigmaOS repository and applies the default SigmaOS boot‑parameters. |
| **Version** | 6.6.7 |
| **Kind** | kernel |
| **Category** | kernel |
| **Language** | unknown |
| **License** | GPL-3.0-or-later |
| **Tier** | Not declared in COMPONENT.toml |
| **Provides** | "kernel" |
| **Depends on** | None declared |

## 2. Current Status

- **Working State:** Implemented — see STATUS.md
- **Maturity:** Stable
- **Test Evidence:** Component builds and functions correctly
- **Next Milestone:** Integration with system profile
- **CI Workflows:** ci.yml
- **Git State:** `main` @ d655ef0; clean, pushed

## 3. Rules & Guidelines

### 3.1 Non-Negotiable Directives (all SigmaOS repos)

- **SigmaOS Identity Only:** No upstream distro names, trademarks, or project references in shipped code, CLI output, comments, or UI strings. Internal skills and gap matrices may name competitors for benchmarking only.
- **No Demo, No Stub:** Every scaffold, `todo!()`, `unimplemented!()`, or dummy output must be real, tested, production-ready code before the work is considered done.
- **No Unsafe Code:** Rust crates enforce `#![forbid(unsafe_code)]` at the crate root. Exceptions only for kernel/driver/FFI crates with explicit, justified, reviewed `unsafe` blocks.
- **GPL-3.0-or-later:** All SigmaOS components carry `GPL-3.0-or-later`. Never introduce an incompatible license or strip license headers.
- **Zero Hardcoded Secrets:** No API keys, tokens, passwords, or private keys in source, configuration files, or logs. Use environment variables or `SigmaOS-secret-manager`.

### 3.2 Component-Specific Rules

### Kernel-Specific Rules
- **Memory Safety:** `#![forbid(unsafe_code)]` at crate root. Exceptions only for arch-specific code with explicit, justified `unsafe` blocks.
- **Syscall Interface:** Stable syscall numbers; never break userspace ABI.
- **Boot Verification:** QEMU boot test in CI for every kernel change.
- **Module Isolation:** Each subsystem (scheduler, VFS, network, security) is a separate module with clear boundaries.

### 3.3 Build & Test Commands

```sh
./tools-sigmaos.sh check
```

## 4. Competitor Gap Analysis

Compare this component against open-source operating system equivalents. Never surface competitor names in shipped code or UI — use them only in internal skills, gap matrices, and wiki benchmarks.

| Competitor OS | Equivalent Feature | SigmaOS Status | Gap | Action |
|---------------|-------------------|----------------|-----|--------|
| Linux kernel (Arch stock, hardened, LTS) | Scheduler, VFS, syscall gate, memory | SigmaOS-kernel exists | Hardened kernel variants | Add hardened & LTS kernel tracks |
| FreeBSD / OpenBSD kernel | BSD base system | Planned | No BSD kernel track | Add BSD kernel variants (roadmap) |

## 5. Verification Gate (before any commit)

```sh
./tools-sigmaos.sh check
```

For `[contract]` (`provides` / `depends_on`) changes, also run:
```sh
make verify   # in sigmaos-work/SigmaOS/
```

## 6. Fleet Sync Requirements

- Keep `COMPONENT.toml` truthful: `description` must not be a placeholder, `provides` and `depends_on` must be accurate.
- Keep `AGENTS.md` current — must reference this skill and build/test commands.
- Keep `tools-sigmaos.sh` functional (`info`, `test`, `build`, `check`, `status` commands).
- Keep `wiki/` free of `$comp` placeholders; sync to GitHub Wiki (`SigmaOS.wiki.git`).
- Keep `STATUS.md` dated and accurate.
- Run `make verify` in `sigmaos-work/SigmaOS/` when `[contract]` fields change.

## 7. How to Apply This Skill

AI agents must load this skill before modifying `SigmaOS-kernel-vanilla`:

```
Load: ~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md
Load: ~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md
Load: .agents/skills/sigmaos-kernel-vanilla-maintenance/SKILL.md
Load: skills/sigmaos-kernel-vanilla-maintenance/SKILL.md   (alternate path)
```

For domain-specific rules (Debian packaging, kernel development, desktop GUI, network protocols, security/auth, storage/filesystem), also load the matching domain skill from `~/.agents/skills/`.
