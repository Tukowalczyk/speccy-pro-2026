<h1 align="center">Speccy Pro 2026 - Hardware Diagnostics & Thermal Monitoring for Windows 10/11</h1>

<p align="center"><i>Speccy Pro 2026 scans every component in a Windows 10/11 system and reports temperatures, fan speeds and SMART attributes in a single exportable snapshot. This page documents requirements, configuration paths, CLI flags, shortcuts and known failure modes for IT admins and power users who deploy it across fleets.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat&labelColor=161b22" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-06b6d4?style=flat&labelColor=161b22" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Speccy Pro 2026 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://tukowalczyk.github.io/speccy-pro-2026/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#report-format-comparison">Report Format Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Speccy Pro 2026 reads motherboard, CPU, GPU, storage and memory telemetry through WMI, kernel drivers and NVMe pass-through, then writes the result to a dated snapshot file.

### What It Does

The scanner enumerates every attached device, resolves SPD and SMART data where the controller exposes it, and samples thermal sensors at a configurable interval. Snapshots include a timestamp, machine fingerprint, firmware revisions and a diff against the previous capture so you can spot a failing drive or a fan that stopped spinning.

### Who It Is For

Fleet administrators validating pre-deploy hardware, repair technicians triaging thermal throttling complaints, and power users planning upgrades who need exact DIMM part numbers and free M.2 slots. The CLI is intended for scheduled collection via Task Scheduler or a remote management agent.

### What Ships in the Build

The installer drops the GUI (`SpeccyPro.exe`), the headless collector (`speccypro-cli.exe`), a signed kernel driver for sensor access, and a hardware ID database that is refreshed on the configured update channel. No bundled browser toolbars or third-party runtimes.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 1809 (x64) | Windows 11 23H2 or later |
| CPU | Dual-core 1.6 GHz | Quad-core 2.5 GHz or faster |
| RAM | 2 GB | 4 GB (8 GB for fleet scans) |
| Display | 1024x768 | 1920x1080 |
| Storage | 250 MB free | 1 GB free for snapshot history |
| Sensor access | Standard user for CPU/RAM/disk | Local admin for full SMART and fan RPM |

## Key Features

* **Unified Snapshot Export** , writes HTML, JSON, CSV or XML in one pass with a machine-readable schema version.
* **SMART Attribute Readout** , pulls raw and normalized values from SATA, NVMe and USB-attached drives that expose the pass-through interface.
* **Fan and Thermal Sampling** , polls Super I/O, EC and GPU sensors at a 1 to 60 second interval.
* **Snapshot Diffing** , compares two captures and flags changed firmware, degraded SMART, and missing devices.
* **Headless Collector** , runs `speccypro-cli.exe` from Task Scheduler without a logged-in desktop session.
* **Upgrade Planner View** , lists DIMM slots, part numbers, free M.2 and SATA ports, and current GPU slot width.
* **Driver-Free Fallback Mode** , degrades to WMI-only readings when the kernel driver cannot load.
* **Portable Capture** , runs from a USB stick with `--portable` and writes no registry keys.

## Configuration

### Configuration files and folders

| Path | Purpose |
|------|---------|
| `%LOCALAPPDATA%\SpeccyPro2026\config.json` | Per-user settings, sensor polling interval, UI preferences |
| `%LOCALAPPDATA%\SpeccyPro2026\snapshots\` | Default output folder for HTML, JSON, CSV and XML exports |
| `%APPDATA%\SpeccyPro2026\schedules\` | Saved Task Scheduler definitions created from the GUI |
| `%PROGRAMDATA%\SpeccyPro2026\hardware.db` | Shared hardware ID and SPD database, refreshed per channel |
| `%PROGRAMDATA%\SpeccyPro2026\logs\collector.log` | Rolling log from `speccypro-cli.exe`, capped at 10 MB |
| `%PROGRAMDATA%\SpeccyPro2026\driver\` | Signed kernel driver package and version manifest |

### Key settings

| Setting | Default | Notes |
|---------|---------|-------|
| `poll_interval_sec` | `5` | Range 1 to 60. Lower values raise CPU use during live view |
| `export_format` | `html` | Accepts `html`, `json`, `csv`, `xml` |
| `autostart_tray` | `false` | Registers a per-user Run key; disable for kiosk images |
| `update_channel` | `stable` | `stable`, `beta`, `lts`. LTS pins the hardware DB for 12 months |
| `log_level` | `warn` | `error`, `warn`, `info`, `debug`. Debug writes sensor raw bytes |
| `telemetry_optin` | `false` | Sends anonymous sensor failure counts only, no hardware IDs |
| `require_admin_for_smart` | `true` | Set `false` to skip SMART rather than prompt for elevation |

## Report Format Comparison

| Format | Schema Versioned | Human Readable | Typical Size (mid-range desktop) | When to Pick |
|--------|------------------|----------------|----------------------------------|--------------|
| HTML | Yes (embedded meta) | Yes, self-contained | 1.2 MB | Sending a snapshot to a vendor or technician |
| JSON | Yes, strict | No | 340 KB | Feeding a CMDB, ticketing system or diff script |
| CSV | Flat, header row | Yes, in Excel | 90 KB | Bulk fleet analysis in a spreadsheet |
| XML | Yes, XSD available | Marginal | 410 KB | Legacy RMM ingestion pipelines |
| PDF | No | Yes, print-ready | 2.8 MB | Warranty claims requiring a signed-looking artifact |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Start or refresh full scan | `F5` |
| Export snapshot with last-used format | `Ctrl+E` |
| Open export dialog to choose format | `Ctrl+Shift+E` |
| Copy selected sensor row to clipboard | `Ctrl+C` |
| Copy the full current view as tab-separated text | `Ctrl+Shift+C` |
| Toggle live sensor polling | `Space` |
| Open Settings | `Ctrl+,` |
| Open the snapshot diff window | `Ctrl+D` |
| Switch to the CLI-equivalent command for current view | `Ctrl+Shift+L` |
| Send to system tray and keep polling | `Ctrl+W` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--scan` | none | Runs a full hardware scan and exits after writing the snapshot |
| `--format` | `html\|json\|csv\|xml\|pdf` | Selects the output format |
| `--out` | path | Destination file or folder; overrides the default snapshot directory |
| `--compare` | path | Diffs the current scan against a prior snapshot and exits non-zero on change |
| `--portable` | none | Runs without touching registry or `%APPDATA%` |
| `--driver-mode` | `auto\|kernel\|wmi` | Forces the sensor backend for troubleshooting |
| `--quiet` | none | Suppresses console output, leaves only the log file |
| `--timeout` | seconds | Aborts the scan if any device probe exceeds the limit |

```bash
speccypro-cli.exe --scan --format json --out "D:\fleet\%COMPUTERNAME%.json" --driver-mode kernel --timeout 45
```

| Exit Code | Meaning |
|-----------|---------|
| `0` | Scan completed, snapshot written |
| `2` | Invalid argument or unwritable output path |
| `4` | Kernel driver failed to load, WMI fallback used |
| `8` | One or more devices could not be probed within the timeout |
| `16` | `--compare` detected a change against the reference snapshot |

## Troubleshooting

### SMART data missing for NVMe drives

Snapshot shows storage capacity but every SMART field reads as empty or `N/A`.

1. Confirm `require_admin_for_smart` is `true` and relaunch `speccypro-cli.exe` from an elevated prompt.
2. Run with `--driver-mode kernel` and inspect `%PROGRAMDATA%\SpeccyPro2026\logs\collector.log` for `NVME_PASSTHRU` errors.
3. Check whether the drive is behind a RAID or Intel RST controller; NVMe pass-through is blocked on some OEM firmware.
4. Update the hardware DB by setting `update_channel` to `beta` and running a scan once.
5. Attach the drive to a direct M.2 slot to isolate controller interference.

### Kernel driver fails to load after a Windows update

The GUI opens in WMI-only mode, fan RPM and some temperatures are blank, and the log reports `STATUS_DRIVER_BLOCKED`.

1. Verify Core Isolation and Memory Integrity settings under Windows Security; the signed driver may be quarantined after a feature update.
2. Reinstall the driver package from `%PROGRAMDATA%\SpeccyPro2026\driver\` using `pnputil /add-driver speccypro.inf /install`.
3. Reboot and confirm `SpeccyPro Sensor Driver` appears under Device Manager, System devices.
4. If the driver remains blocked, set `--driver-mode wmi` and note the degraded capabilities in the snapshot header.
5. Open a support ticket with the driver version string from the manifest and the Windows build number.

### Scheduled scans run but no snapshot files appear

Task Scheduler reports success, but the output folder is empty or only contains zero-byte files.

1. Check the task's "Start in" directory and set it to a path the service account can write to.
2. Add `--out` with an absolute path; relative paths resolve against `System32` under a service context.
3. Grant the service account Modify rights on the target folder, not just Read and Execute.
4. Confirm `--timeout` is not set lower than the slowest device probe on that machine class.
5. Review `collector.log` for `EXIT_CODE=2` entries indicating a rejected output path.

### Export to PDF hangs at 90 percent

The progress bar stalls while generating the PDF and the process must be killed.

1. Check for a non-embedded font referenced by a device name or vendor string; PDF generation blocks on missing fonts.
2. Export to JSON first to confirm the scan itself completed, then retry PDF.
3. Exclude the failing device from the report with the snapshot filter, then regenerate.
4. If the issue persists, switch to HTML export, which has no font dependency, for that machine.

## FAQ

### Can I capture a snapshot on a machine with no user logged in?

Yes. Register `speccypro-cli.exe` with Task Scheduler under a service account and pass `--quiet`. The collector does not require an interactive session, though SMART and fan readings require that account to have local admin rights.

### How does snapshot diffing decide a machine has changed?

`--compare` checks firmware revisions, DIMM part numbers, device presence and any SMART attribute that crossed a threshold defined in `config.json`. It exits with code `16` and writes a small delta file next to the new snapshot; cosmetic fields like timestamps are ignored.

### Does Speccy Pro 2026 send hardware identifiers anywhere?

Only if `telemetry_optin` is set to `true`, and even then the payload contains sensor failure counters and driver version, never serial numbers, machine names or SMART raw values. Portable runs with `--portable` write nothing outside the chosen output path.

## Notes

Speccy Pro 2026 is an independent hardware diagnostics tool. Windows, Windows 10 and Windows 11 are trademarks of Microsoft Corporation. NVMe is a trademark of NVM Express, Inc. SMART is a trademark of the T13 technical committee. All other product names are the property of their respective owners.