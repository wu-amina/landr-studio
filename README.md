<h1 align="center">Landr Studio - Static Landing Page Builder for Windows 10/11</h1>

<p align="center"><i>Landr Studio assembles marketing pages from reusable blocks, lets you edit copy and styles inside a live preview, and writes plain static HTML for any host. This page covers requirements, settings, keyboard shortcuts, CLI flags, and Windows troubleshooting.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-3fb950?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-dc2626?style=flat" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Landr Studio on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://wu-amina.github.io/landr-studio/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#export-format-comparison">Export Format Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Landr Studio is a block-based page composer for Windows that produces self-contained static HTML. Editors work against a live preview of the real export output, so what renders in the preview is what ships to the web host.

### What It Does

The app maintains a project file containing block instances, a shared style sheet, and per-page copy. Each block is a prebuilt layout slot (hero, feature grid, pricing table, testimonial strip, footer, and so on) with configurable fields, and export flattens the project into HTML, CSS, and asset files with no runtime dependency.

### Who It Is For

The tool is aimed at solo marketers, agency builders, and developers who need a landing page without standing up a CMS. Non-technical editors can change copy inside the preview while engineers keep the block templates under review in version control.

### What Ships in the Build

The installer includes the editor executable, a bundled preview engine, a block template library, the CLI helper used for batch exports, and a sample project. Static output is written to a chosen folder and can be uploaded as-is.

## Requirements

| Spec | Minimum | Recommended |
| --- | --- | --- |
| OS | Windows 10 version 1909 (64-bit) | Windows 11 22H2 or later |
| CPU | Dual-core 2.0 GHz | Quad-core 2.8 GHz or faster |
| RAM | 4 GB | 8 GB or more for large projects |
| GPU / display | DirectX 11 capable, 1280x720 | 1920x1080 or higher, hardware acceleration on |
| Storage | 500 MB free for install | 2 GB free for projects and export caches |
| Preview engine | Chromium-based preview, software rendering fallback | GPU-accelerated preview with offscreen rendering enabled |

## Key Features

* **Block Library** , drag reusable blocks into the page tree and reorder them from the outline panel.
* **Live Preview** , renders the actual export markup so edits match the published result.
* **Copy Editing** , replaces text fields inline without touching the source block definition.
* **Style Tokens** , edits colors, spacing, and typography through shared variables that propagate to every block.
* **Static Export** , writes HTML, CSS, and assets into a self-contained folder ready for upload.
* **Template Variants** , clones a project and swaps block variants to produce alternate page layouts.
* **Project Diffing** , compares two saved revisions and lists changed blocks, copy fields, and tokens.
* **CLI Export** , runs unattended exports from a scheduled task or build script.

## Configuration

| Path | Purpose |
| --- | --- |
| `%LOCALAPPDATA%\LandrStudio\projects\` | Default project file location, one `.landr` file per page or site |
| `%LOCALAPPDATA%\LandrStudio\cache\` | Preview render cache and thumbnail store, safe to delete |
| `%APPDATA%\LandrStudio\settings.json` | User preferences including theme, keybinds, and update channel |
| `%APPDATA%\LandrStudio\blocks\` | User-added block templates layered over the bundled library |
| `%PROGRAMDATA%\LandrStudio\export-profiles\` | Machine-wide export profiles shared by all user accounts |
| `%LOCALAPPDATA%\LandrStudio\logs\` | Rolling diagnostic logs for preview, export, and CLI runs |

| Setting | Default | Notes |
| --- | --- | --- |
| Update channel | Stable | Switch to Beta to receive preview builds earlier |
| Hardware acceleration | Enabled | Disable when preview shows artifacts on older GPUs |
| Auto-save interval | 2 minutes | Adjustable from 30 seconds to 10 minutes |
| Preview refresh on edit | Immediate | Set to On blur to reduce CPU on large projects |
| Telemetry | Opt-out | Can be turned off in Settings, Privacy tab |
| Log level | Info | Raise to Debug when reporting export issues |
| Export cleanup | Keep assets | Set to Prune unused to strip orphan files from output |

## Export Format Comparison

| Export target | Output files | Relative speed | Asset size | Best for |
| --- | --- | --- | --- | --- |
| Static HTML folder | `index.html`, `assets/` | Baseline | Moderate | Direct upload to any web host |
| Single-file HTML | One `.html` with inlined CSS | About 30% slower | Larger by 15-40% | Email attachments and quick demos |
| Minified HTML | Minified HTML and CSS | About 10% slower | Smaller by 20-35% | Production sites behind a CDN |
| Template package | HTML plus editable block JSON | Fastest | Largest | Handing a page to another Landr Studio user |

## Keyboard Shortcuts

| Action | Shortcut |
| --- | --- |
| Save project | `Ctrl+S` |
| Save project as new revision | `Ctrl+Shift+S` |
| Open project | `Ctrl+O` |
| New block in selected slot | `Ctrl+B` |
| Duplicate selected block | `Ctrl+D` |
| Toggle live preview | `Ctrl+P` |
| Export to HTML | `Ctrl+E` |
| Toggle outline panel | `Ctrl+Shift+O` |
| Open style tokens | `Ctrl+Shift+T` |
| Copy export path to clipboard | `Ctrl+Shift+C` |

## Command-Line Options

The bundled `landr.exe` helper performs headless exports and validation.

| Flag | Argument | Purpose |
| --- | --- | --- |
| `--project` | Path to `.landr` file | Selects the project to process |
| `--out` | Output folder | Destination for exported HTML and assets |
| `--format` | `html`, `single`, `minified`, `template` | Picks the export format |
| `--profile` | Profile name | Applies a named export profile from ProgramData |
| `--validate` | None | Checks block references and links without writing output |
| `--quiet` | None | Suppresses progress output, errors still print |
| `--log-level` | `info`, `debug`, `warn` | Overrides the configured log level for this run |
| `--force` | None | Overwrites a non-empty output folder |

```bash
landr.exe --project "C:\Pages\launch.landr" --out "C:\Pages\dist" --format minified --force
```

| Exit Code | Meaning |
| --- | --- |
| 0 | Export completed |
| 2 | Project file missing or unreadable |
| 3 | Validation failed, block or link errors found |
| 4 | Output folder not writable |
| 5 | Preview engine failed to initialize |

## Troubleshooting

### Preview renders blank or white

The preview pane loads but shows an empty canvas after opening a project.

1. Open Settings, Performance, and toggle Hardware acceleration off, then restart the app.
2. Clear the preview cache folder under `%LOCALAPPDATA%\LandrStudio\cache\`.
3. Confirm the project blocks reference the bundled library and not a removed user block.
4. Run `landr.exe --project <path> --validate` to surface broken block references.

### Export fails with exit code 4

The CLI or the Export command reports an unwritable output folder.

1. Confirm the output path is not inside a OneDrive or network folder with pending sync locks.
2. Check that the Windows user account has write permission on the target folder.
3. Pass `--force` to allow overwriting a non-empty folder.
4. Try exporting to a local path under `%LOCALAPPDATA%` to isolate permission issues.

### Styles change after export

The published page does not match the live preview after copying files to the host.

1. Verify that the `assets/` folder was uploaded alongside `index.html`.
2. Set Export cleanup to Prune unused and re-export to remove stale CSS.
3. Clear the browser cache or check for a CDN serving an older stylesheet.
4. If using single-file export, confirm the host did not strip inline styles.

### App stalls on large projects

Editing becomes sluggish when a project contains many blocks or large images.

1. Set Preview refresh on edit to On blur.
2. Disable Hardware acceleration if the GPU driver is outdated.
3. Move oversized images out of the project and reference them from a CDN.
4. Raise Log level to Debug and inspect timing entries in the log folder.

## FAQ

### Can two editors work on the same project file at once?

No. Landr Studio writes the entire `.landr` file on save, so concurrent edits will overwrite each other. Store projects in version control and coordinate saves, or split pages into separate project files.

### Does exported HTML require any JavaScript?

Blocks are exported as static markup with optional small scripts only where a block declares interactive behavior, such as a pricing toggle. You can disable scripts per block in the block settings before export.

### How do I move a project to another machine?

Copy the `.landr` file and any custom blocks from `%APPDATA%\LandrStudio\blocks\`. Export profiles in `%PROGRAMDATA%\LandrStudio\export-profiles\` must be copied separately if the destination machine needs them.

## Notes

Landr Studio is an independent Windows application. Windows is a trademark of Microsoft Corporation. Chromium is referenced only to describe the bundled preview engine. All other product names belong to their respective owners.