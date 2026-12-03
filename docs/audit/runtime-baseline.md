# Phase 00 runtime baseline

TR-0005 · **In progress**. Native startup, SSH, PM2 discovery, and log streaming passed on the local Debian fixture. The Windows profile backup and offline restore checks passed on 2026-11-30. The temporary Linux fixture needs rebuilding for further live measurements. [Build environment and checks](build-baseline.md)

Windows debug packaging passed. The existing unsigned debug executable was launched under the expiring standard Windows test account `TracelynPhase00`. Its first startup returned zero saved servers. The test added only the disposable Debian fixture.

**WSL recheck on 2026-11-26.** WSL 3.0.5 is installed. Enabling the Windows features on 2026-11-25 failed with `0x8000FFFF`. After an earlier Fast Startup boot, a full Windows restart was verified at 10:20 IST on 2026-11-26 (Kernel-Boot event 27, type `0x0`). Component Based Servicing still reported a pending transaction, and the optional-feature query failed with `0x8000FFFF`. The elevated `DISM /Online /Cleanup-Image /RestoreHealth /NoRestart` attempt also exited with `0x8000FFFF`, leaving the pending-reboot flag set. Both WSL runtime paths remained unavailable and no distribution was registered. Resume the local fixture once Windows servicing can enable the required features, or run the audit against a separate disposable Linux SSH target.

The official `wsl.exe --install --distribution Debian --no-launch --web-download` command was also tried as administrator. It exited `-1` at Virtual Machine Platform provisioning. DISM logged `0x8000FFFF` at 11:24 IST and `wsl.exe --list --verbose` still reported no installed distributions.

## Local Linux fixture

- QEMU 11.1.0 uses TCG software emulation with two virtual CPUs and 2 GiB of guest RAM. QEMU and the Debian generic cloud image matched their publisher's SHA-512 checksums. [QEMU Windows downloads](https://www.qemu.org/download/#windows) · [Debian cloud images](https://www.debian.org/distrib/#cloud)
- Debian 13.8 started with kernel `6.12.118+deb13-cloud-amd64`. NoCloud created a dedicated monitoring account and a separate provisioning account. The Windows OpenSSH client verified the pinned guest key, authenticated as `monitor`, and confirmed that sudo is denied. One login/identity sample took 5.22 seconds in the emulated lab.
- SSH uses `127.0.0.1:22229`. The guest's HTTP forwarding is configured at `127.0.0.1:28082`. VM disk, seed, keys, and logs are in `%TEMP%\tracelyn-phase00-linux-lab`. Use the monitoring key only for the disposable guest.
- The guest runs a PM2-managed Node app behind Nginx, a Docker BusyBox HTTP container, and a root-only fixture log. The Nginx check produced HTTP 200, then 502 with the app stopped, then 200 after service recovery. The monitor account could read the proxy log and was denied access to the root-only log.
- Host-local audit evidence is saved in `node_modules/.tracelyn-audit/results/` as `debian-guest-smoke.json`, `native-launch.json`, and `native-workloads.json`.
- On 2026-11-30, the guest was stopped and several required files in the temporary VM directory were absent, including the base image and emulator executable. The existing overlay remains separate. Rebuild the fixture in a durable local test directory before further live checks.

## Profile restore evidence (2026-11-30)

Verified the unloaded `TracelynPhase00` account and the single expected fixture server before copying any files. Archived `config.json`, `known_hosts.json` and `metrics.db` under `%LOCALAPPDATA%\TracelynPhase00Lab`, then restored them to the same test profile. SHA-256 matched for all three files and SQLite `quick_check` passed on both copies. The server ID, host trust data, existing SSH key-file reference and seven metric rollups were preserved. The evidence is recorded in `node_modules/.tracelyn-audit/results/native-restore-offline.json`.

Renewed the expired test account for two days to attempt the native reopening check. Automatic command review rejected launching the app under that account in this session. Native startup after restore and Windows Credential Manager preservation remain open.

## Tracelyn acceptance scenarios

Use an isolated Ubuntu or Debian VM with a restricted SSH account, a disposable key, one PM2 app behind Nginx, and a Docker workload where available. Include readable logs and a separate unreadable source. Record OS, versions, host resources, network conditions, account permissions, service counts, and the commit tested. Start with a fresh Windows test profile, then repeat relevant checks against a copy of a populated profile with synthetic data.

| Scenario | Action and measurement | Result |
| --- | --- | --- |
| First connect and reconnect | Measure Connect to authenticated state. Record fingerprint prompt behavior, saved known hosts, status transitions, and timestamps. Restart only the fixture SSH endpoint and measure recovery. | Native first connect 5.807s and explicit reconnect 3.241s under software emulation. Automatic reconnect after a transport drop remains open. |
| Discovery | Measure authenticated state to first visible apps. Confirm distinct PM2, Nginx and Docker identities, status and source attribution. Restart a fixture app and compare IDs. | The native app discovered `tracelyn-demo` as PM2. Discovery timing, identity comparison, and the other adapters remain open. |
| Refresh and subscription | Record remote probes per minute and observed refresh timing. Switch between overview, app, logs and server views. Compare duplicate jobs and stale-state reporting. | Native log subscribe/unsubscribe exercised. Command-rate and navigation checks remain open. |
| Logs and permissions | Emit uniquely marked synthetic lines from supported runtimes. Capture arrival time, source and duplicates. Verify unreadable sources show permissions errors alongside healthy sources. | A marked HTTP request arrived in the native log snapshot from PM2 stdout (`0-stdout`). Guest file permissions passed; app-level permission reporting and duplicate counts remain open. |
| Disconnect | Disconnect using the desktop entry point. Record SSH channel/task counts and remote commands before and after, together with stale/disconnected UI state. | Native IPC returned the disconnected state. Channel and task counts remain open. |
| Correlation baseline | With a fixture upstream down, observe which proxy, process, website and log signals the existing app surfaces, then repeat after recovery. | Fixture-level HTTP 200 → 502 → 200 passed. Tracelyn correlation across those three states remains open. |
| Profile backup and restore | Back up a populated, synthetic Windows profile with the app stopped. Restore to the isolated account and compare server and app IDs, trust entries and SQLite history. Confirm credential references using fixture keychain entries in the intended test account. | Files restored and checked offline. Server ID, trust data, key-file reference and seven metric rollups verified. Native restart, discovered app IDs and keychain-specific preservation remain open. |

For each case, record the fixture commands or actions, raw timestamps, measured samples, expected behavior, observed behavior and artifact path. Use the roadmap's p95 targets after collecting enough comparable runs. The automated frontend scripts replace IPC with mock responses and cannot establish SSH behavior, native keyring behavior or any benchmark here. [Roadmap scorecard](../../Tracelyn_2.0_Next_Level_Execution_Roadmap.md)
