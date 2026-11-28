<h1 align="center">Autocad LT 2026 - Professional 2D Drafting Software on Windows 10/11</h1>

<p align="center"><i>Autocad LT 2026 delivers precise 2D drafting, annotation, and plotting for architects, engineers, and construction professionals. This page documents system requirements, configuration paths, keyboard shortcuts, CLI flags, and troubleshooting steps for Windows 10/11 deployments.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2b8a3e?style=flat&labelColor=161b22" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-8957e5?style=flat&labelColor=161b22" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Autocad LT 2026 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://zainabbozkurt.github.io/autocad-lt-2026/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#format-comparison">Format Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Autocad LT 2026 is a focused 2D drafting application that pairs precise geometry tools with full annotation, dimensioning, and plotting workflows. It targets floor plans, construction documents, and detail sheets rather than 3D modeling.

### What It Does

Draws and edits lines, arcs, polylines, splines, and hatches with object snaps and dynamic input. Dimensions, multileaders, and tables attach to geometry, then publish through layouts and plot styles.

### Who It Is For

Architectural drafters, MEP and civil detailers, construction estimators, and facilities teams who exchange DWG files with consultants. It is not intended for 3D solids modeling, point clouds, or parametric assemblies.

### What Ships in the Build

The installer includes the drafting engine, layer and block management, sheet set support, the plotting subsystem, and the batch command wrapper. Optional Express Tools install alongside the main package in the same MSI.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 22H2 (64-bit) | Windows 11 23H2+ (64-bit) |
| CPU | 2.5 GHz dual-core, SSE2 | 3.0 GHz quad-core or higher |
| RAM | 8 GB | 16 GB or more |
| GPU / Display | 1 GB VRAM, 1920x1080, DirectX 11 | 4 GB VRAM, 2560x1440, DirectX 12 |
| Storage | 12 GB free SSD space | 30 GB free NVMe space |
| Licensing | Autodesk ID sign-in with active LT subscription | Named-user license with offline grace token |

## Key Features

* **Object Snaps and Tracking** , locks cursor to endpoints, midpoints, intersections, and perpendicular points during edits.
* **Dynamic Blocks** , swaps visibility states and stretches geometry without redefining block references.
* **Annotative Scaling** , resizes text, dimensions, and multileaders automatically per viewport scale.
* **Layer States** , saves and restores visibility, color, and linetype combinations across drawings.
* **Sheet Set Manager** , publishes and renumbers multiple layouts from a single tree view.
* **Plot Style Tables** , maps color and lineweight per output device through CTB and STB files.
* **PDF and DWF Import** , converts referenced sheets to editable geometry with automatic layer mapping.
* **Batch Plot Engine** , queues DWG and DXF output to plotter devices or PDF without opening each drawing.

## Configuration

| Path | Purpose |
|------|---------|
| `%APPDATA%\Autodesk\Autocad LT 2026\R26.0\enu\Support` | User support files, custom CUIx menus, and tool palettes |
| `%APPDATA%\Autodesk\Autocad LT 2026\R26.0\enu\Plotters` | PC3 plotter configuration files |
| `%LOCALAPPDATA%\Autodesk\Autocad LT 2026\R26.0\enu\Logs` | Session, crash, and license logs |
| `%PROGRAMDATA%\Autodesk\Autocad LT 2026\R26.0` | Machine-wide support, default templates, and plot styles |
| `%PROGRAMDATA%\Autodesk\CLM\LGS` | Local license and entitlement cache |
| `%USERPROFILE%\Documents\AcadLT\Templates` | Default DWT drawing templates |

| Setting | Default | Notes |
|---------|---------|-------|
| `SAVETIME` | 10 minutes | Autosave interval in minutes; set 0 to disable |
| `ISAVEBAK` | 1 | Enables BAK backup on each save; 0 disables |
| `AUTOSAVE` | 1 | Master toggle for autosave, separate from SAVETIME |
| `PLOTTRANSPARENCYOVERRIDE` | 1 | Honors layer transparency on plot; 2 forces opaque |
| `MIRRTEXT` | 0 | Mirrored MText stays readable when set to 0 |
| `DWGCHECK` | 2 | Full DWG audit on open; 0 skips verification |
| `STARTMODE` | 1 | Shows Start tab on launch; 0 opens blank drawing |

## Format Comparison

| Format | Native Read | Native Write | Typical Size (A1 sheet) | When to Pick |
|--------|-------------|--------------|-------------------------|--------------|
| DWG | Yes | Yes | 800 KB to 4 MB | Full round-trip editing with consultants |
| DXF (ASCII) | Yes | Yes | 2 MB to 12 MB | CAD interchange with non-Autodesk tools |
| DXF (binary) | Yes | Yes | 1 MB to 6 MB | Faster load on legacy viewers |
| PDF | Yes (import) | Yes (plot) | 300 KB to 2 MB | Client review and permit submission |
| DWF | Yes (import) | Yes (publish) | 200 KB to 1.5 MB | Secure markup for contractor review |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Toggle Object Snap | `F3` |
| Toggle Ortho Mode | `F8` |
| Toggle Polar Tracking | `F10` |
| Toggle Dynamic Input | `F12` |
| Open Layer Properties Manager | `Ctrl+L` (via `LA` alias) |
| Open Properties Palette | `Ctrl+1` |
| Open DesignCenter | `Ctrl+2` |
| Save current drawing | `Ctrl+S` |
| Plot current layout | `Ctrl+P` |
| Repeat last command | `Spacebar` or `Enter` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `/b` | script file path | Runs a SCR script after loading the drawing |
| `/ld` | ARX or DBX path | Loads a compiled extension at startup |
| `/nologo` | none | Suppresses the splash screen during batch runs |
| `/plot` | layout name | Plots the named layout using the active plot config |
| `/t` | DWT path | Starts a new drawing from the specified template |
| `/r` | DWG path | Recovers the drawing before opening |
| `/s` | support path | Overrides the support file search path |
| `/product` | LT | Forces the LT product profile on multi-install hosts |

```bash
"C:\Program Files\Autodesk\Autocad LT 2026\acadlt.exe" /nologo /b "C:\scripts\publish.scr" "C:\projects\plan-A.dwg"
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Success, no errors |
| 1 | Script error, command aborted |
| 2 | Drawing load or recover failure |
| 3 | License check failed |
| 4 | Plotter device unreachable |

## Troubleshooting

### Plot output drops to black and white

Layers print monochrome even though CTB is configured for color.

1. Confirm `PLOTTRANSPARENCYOVERRIDE` is set to 1.
2. Verify the active CTB in the plot dialog matches the sheet set.
3. Check that `PLOTSTYLEPOLICY` is 0 (CTB-based), not 1 (named).
4. Run `AUDIT` then `PURGE` on the drawing before re-plotting.

### License sign-in fails on a domain-joined machine

Autodesk ID login hangs or returns an offline error despite a valid subscription.

1. Confirm outbound TLS on port 443 to `*.autodesk.com` is allowed.
2. Clear `%LOCALAPPDATA%\Autodesk\Autocad LT 2026\R26.0\enu\Logs` and retry.
3. Sign out of the Autodesk Identity Manager in Windows credential manager.
4. Re-run the installer repair to reset the CLM entitlement cache.

### Dynamic input blocks Object Snap

Snap markers do not appear even though F3 is on.

1. Toggle `F12` off and on to reset the input state.
2. Check `OSMODE` system variable returns a nonzero bitmask.
3. Run `OPTIONS` > Drafting, confirm running snaps are enabled.
4. Reset the CUIx by renaming the profile in `%APPDATA%\Autodesk\Autocad LT 2026`.

### DXF import from a third-party tool breaks dimensions

Dimensions import as exploded text after opening a vendor DXF.

1. Set `DIMASSOC` to 2 before import so dimensions stay associative.
2. Use `DXFIN` with `RECOVER` option instead of File > Open.
3. Verify the source DXF was saved as AutoCAD 2018 or newer format.
4. Re-dimension affected views using `DIMREASSOC` after import.

## FAQ

### Can I open a drawing saved in a newer DWG version than my LT build supports?

No. DWG is version-locked forward. Save-as 2018 format from the newer host first, or request a DXF export from the sending party. To open older versions, LT 2026 reads every DWG back to Release 14 without conversion.

### Does LT 2026 support LISP customization and external ARX tools?

LISP is not available in LT; it requires full AutoCAD. ARX and ObjectARX are likewise blocked. LT 2026 supports CUIx menus, macros, DIESEL expressions, and the script engine through `/b`. Tools that depend on `vl-load-com` or `vla-` functions will not run.

### How do I share a drawing with a contractor who has no CAD software?

Publish to PDF or DWF from the Sheet Set Manager, enabling the "Include hyperlinks" and "Layer information" options. DWF preserves sheet structure and supports markup in the free Design Review viewer. Set `PLOTTRANSPARENCYOVERRIDE` before publishing to keep layer transparency intact.

## Notes

Autocad, AutoCAD LT, DWG, DXF, DWF, and Autodesk are trademarks of Autodesk, Inc. This documentation is provided for informational use with Windows 10/11 deployments. Refer to Autodesk's official release notes for authoritative licensing, feature, and support terms.