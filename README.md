<h1 align="center">Wireshark 4 Pro - Packet Analysis and Traffic Inspection for Windows 10/11</h1>

<p align="center"><i>Wireshark 4 Pro is a network protocol analyzer for Windows 10/11 used by network admins, security analysts, and developers to capture and inspect live traffic. This page documents requirements, configuration paths, CLI flags, keyboard shortcuts, and fixes for common capture problems on Windows.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-ffa500?style=flat" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Wireshark 4 Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://barbosaomer2.github.io/wireshark-4-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#capture-mode-comparison">Capture Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Wireshark 4 Pro pairs a native Windows GUI with a capture engine built on libpcap/Npcap and a dissector library covering hundreds of protocols. The notes below describe the Windows build's file layout, invocation flags, and runtime behavior.

### What It Does

Captures frames on selected interfaces in promiscuous or monitor mode, decodes them layer by layer, and applies display filters to isolate flows. Live captures can be streamed to disk as pcapng while the dissector tree updates in real time.

### Who It Is For

Network administrators tracing connectivity faults, security staff reviewing suspicious sessions, and application developers debugging protocol behavior on their own LAN or lab segment. No cloud account is required to capture local traffic.

### What Ships in the Build

The installer bundles the Wireshark GUI, the `tshark` console binary, `dumpcap` for privileged capture, `editcap` and `mergecap` for file manipulation, plus the Npcap driver prompt. USB, Bluetooth, and extcap helpers are installed as optional components.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (1809) 64-bit | Windows 11 23H2 or later |
| CPU | Dual-core x86-64, 1.8 GHz | Quad-core, 3.0 GHz or faster |
| RAM | 4 GB | 16 GB for large capture files |
| Display | 1280x720 | 1920x1080, 100% scaling |
| Storage | 500 MB for install | 20 GB free for pcapng capture volumes |
| Capture driver | Npcap 1.79 with WinPcap API compatibility | Npcap loopback and raw 802.11 support enabled |

## Key Features

* **Layer Dissection** , decodes 300+ protocols into an expandable frame tree with per-field byte highlighting.
* **Display Filters** , narrows thousands of captured packets to matching flows using a compiled filter expression syntax.
* **Live Capture** , streams frames from a chosen interface to the packet list while simultaneously writing to pcapng.
* **Follow Stream** , reconstructs TCP, UDP, TLS, and HTTP conversations into a readable text view.
* **IO Graph** , plots throughput and packet rate per protocol over the capture timeline.
* **Coloring Rules** , tags packets by filter match so error and retransmission traffic stands out in the list.
* **Tshark CLI** , decodes, filters, and exports captures in scripted pipelines without launching the GUI.
* **Profile Switching** , swaps filter sets, column layouts, and coloring rules per analysis scenario.

## Configuration

| Path | Purpose |
|---|---|
| `%APPDATA%\Wireshark\preferences` | Global protocol preferences and GUI settings |
| `%APPDATA%\Wireshark\profiles\` | Per-profile folders holding filters, columns, and color rules |
| `%APPDATA%\Wireshark\cfilters` | Saved capture filter bookmarks |
| `%APPDATA%\Wireshark\dfilters` | Saved display filter bookmarks |
| `%LOCALAPPDATA%\Wireshark\` | Session cache and recent file list |
| `%PROGRAMDATA%\Wireshark\` | System-wide extras, Lua plugins, and Npcap registration data |

| Setting | Default | Notes |
|---|---|---|
| Update channel | Stable | Switch to Development to receive pre-release builds |
| Capture auto-stop | Disabled | Set packet or file-size limits under Capture Options |
| Promiscuous mode | Enabled | Disable per-interface to reduce noise on shared links |
| Name resolution | MAC only | Enable network resolution at the cost of capture latency |
| Ring buffer files | 1 | Increase with `-b` for long unattended captures |
| Console log level | Warning | Raise to Debug when troubleshooting dissector errors |
| Telemetry | Off | No usage reporting is transmitted by the Windows build |

## Capture Mode Comparison

| Mode | Throughput | Disk write | CPU load | When to pick |
|---|---|---|---|---|
| Live GUI capture | Up to ~1 Gbps | Off by default | 15 to 30 % | Interactive inspection of a single flow |
| Tshark stream to stdout | Up to ~1.5 Gbps | Off | 20 to 35 % | Pipe filtered output into another tool |
| Dumpcap ring buffer | 2 Gbps+ | Continuous | 5 to 10 % | Long unattended captures on busy links |
| File playback | Limited by disk | Read only | 10 to 25 % | Offline re-analysis of an existing pcapng |
| Remote capture (rpcap) | Link limited | Optional | 10 to 20 % | Capturing a segment reachable only via SSH |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Start capture | Ctrl+E |
| Stop capture | Ctrl+E (toggle) |
| Restart capture | Ctrl+R |
| Open capture file | Ctrl+O |
| Save capture as | Ctrl+S |
| Find packet | Ctrl+F |
| Apply display filter | Ctrl+Return |
| Clear display filter | Ctrl+Shift+X |
| Go to packet number | Ctrl+G |
| Follow TCP stream | Ctrl+Alt+Shift+T |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `-i` | interface name | Select the capture interface (e.g. `\Device\NPF_{GUID}`) |
| `-f` | bpf filter | Apply a capture filter in BPF syntax before packets reach the buffer |
| `-Y` | display filter | Apply a Wireshark display filter during decode |
| `-w` | file path | Write captured frames to a pcapng file |
| `-r` | file path | Read and decode an existing capture file |
| `-c` | packet count | Stop capturing after N packets |
| `-b` | ring options | Configure ring buffer size and file count |
| `-T` | output format | Choose fields, json, pdml, or ek output from tshark |

```bash
tshark -i "\Device\NPF_{A1B2C3D4-0000-0000-0000-000000000000}" -f "tcp port 443" -Y "tls.handshake.type == 1" -w C:\captures\tls.pcapng -c 5000
```

| Exit Code | Meaning |
|---|---|
| 0 | Capture completed without error |
| 1 | Invalid command-line argument or filter syntax |
| 2 | Capture interface could not be opened |
| 3 | Output file could not be written |

## Troubleshooting

### No interfaces listed in the capture dialog

Npcap is installed but the Wireshark interface list is empty.

1. Open an elevated command prompt and run `sc query npcap` to confirm the driver service is running.
2. Verify Npcap was installed with the "Restrict Npcap driver's access to Administrators only" option and relaunch Wireshark elevated.
3. Reinstall Npcap with the loopback and WinPcap API compatibility boxes checked.
4. Restart the Npcap service and reopen Capture Options.

### Capture starts but zero packets appear

The interface opens successfully yet frame counters stay at zero.

1. Confirm the selected adapter corresponds to the active connection under Settings > Network.
2. Disable promiscuous mode in Capture Options if running on a Wi-Fi adapter in managed mode.
3. Check the capture filter for a BPF expression that matches nothing and clear it.
4. Test with `dumpcap -D` and `dumpcap -i <n>` from an elevated shell to isolate the GUI.

### Display filter rejects a valid field name

The filter bar underlines a field in red after upgrading.

1. Run `tshark -G fields` and search for the protocol name to confirm the field still exists.
2. Check whether the field was renamed across Wireshark major versions in the release notes.
3. Verify a profile is not loading a stale `dfilters` entry that shadows the expression.
4. Rebuild the filter from the Field Reference panel in the status bar.

### Saving a large capture fails with a write error

The save dialog reports the file cannot be written after a long session.

1. Confirm the target volume has free space exceeding the in-memory capture size shown in the status bar.
2. Set a ring buffer with `-b filesize:100000` and `-b files:20` to avoid a single oversized file.
3. Ensure the target folder is not on a network share with a file-size quota.
4. Save the current session as pcapng before continuing capture.

## FAQ

### Why does Wireshark 4 Pro ask for administrator rights on launch?

Packet capture uses the Npcap driver, which requires elevated privileges for most adapters. Granting admin rights on first launch also lets the installer register the driver. You can run in a non-admin session if Npcap was configured to allow non-admin access.

### How do I capture traffic on the loopback interface?

Windows loopback capture is provided by the Npcap loopback adapter, which appears as `\Device\NPF_Loopback` in the interface list. If it is missing, reinstall Npcap with the loopback support checkbox enabled, then refresh Capture Options.

### Can I run Wireshark 4 Pro alongside another capture tool?

Yes, provided the second tool uses the WinPcap API exposed by Npcap. Two processes cannot claim the same interface in exclusive mode, so run one in promiscuous mode and the other with promiscuous disabled, or use separate adapters. Tshark and dumpcap can share an interface when both are started with matching capture filters.

## Notes

Wireshark is a registered trademark of the Wireshark Foundation. Npcap is a product of the Nmap Project. Windows and Windows 11 are trademarks of Microsoft Corporation. Feature availability and protocol support vary by build; consult the release notes for the exact version you install.