<h1 align="center">Toon Boom Harmony 24 Advanced - 2D Rigging and Frame-by-Frame Animation for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-23a5d5?style=flat&labelColor=24292e" alt="Version v1.0"></p>

<p align="center"><i>Toon Boom Harmony 24 Advanced - 2D animation software, deformation rigs, bitmap drawing tools, studio pipeline</i></p>

<p align="center"><img src="./assets/cover.png" alt="Toon Boom Harmony 24 Advanced on Windows, reference page banner" width="100%"></p>

<h2 align="center">Windows Installer</h2>

<p align="center">
  <a href="https://zhbozkurt.github.io/toon-boom-harmony-24-advanced/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## What's new in the latest release

* Added native support for importing layered PSD files directly into the Camera view with layer groups preserved as rig hierarchies.
* Fixed a crash in the Node view when disconnecting a deformer node while the rig was in playback mode.
* Improved onion skin rendering performance in bitmap layers by up to 40 percent on multi-core workstations.
* Removed the legacy "PEG Only" export option from the File > Export menu; use the Harmony Scene (.hn) export instead.
* Updated the bundled Python scripting runtime to 3.11.9 for compatibility with newer studio pipeline scripts.

## Recent releases

| Version | Date | Highlights |
|---------|------|------------|
| 24.0.3 | 2025-06-18 | Layered PSD import, deformer crash fix, onion skin speedup |
| 24.0.2 | 2025-04-22 | Bitmap brush stabilization, camera keyframe interpolation fix, UI scaling |
| 24.0.1 | 2025-03-05 | Scripting runtime update, export menu cleanup, timeline scrub fix |
| 24.0.0 | 2025-01-14 | New deformation rig solver, bitmap drawing overhaul, colour management |
| 23.4.8 | 2024-11-19 | Security patch, font browser fix, render queue stability |

## Core features

* Build character rigs with bone chains, curve deformers, and envelope deformers in the Node view.
* Draw and animate directly in bitmap layers with pressure-sensitive brushes and textured brush tips.
* Composite scenes with multi-plane cameras, depth-of-field, and 3D layer positioning.
* Use the Xsheet and Timeline views for frame-by-frame timing, exposure control, and sound scrubbing.
* Apply colour models and palettes with the Colour View, including gradient and texture fills.
* Export to .mov, .mp4, and image sequences via the built-in render engine or the command-line renderer.
* Automate pipeline tasks with Python and JavaScript scripting through the Script Editor.
* Import vector artwork from Illustrator (.ai) and SVG, and bitmap artwork from PSD, PNG, and TGA.

## Migration from previous versions

Harmony 24 Advanced introduces a new deformation rig solver that changes how bone and curve deformers are evaluated in the Node view. Scenes saved in version 23 and earlier open in 24 with their rigs intact, but a one-time rig recalculation runs on first load and may shift curve deformer handles slightly. The "PEG Only" export option has been removed, and the legacy bitmap brush engine is no longer selectable; scenes referencing it fall back to the current brush engine. Settings for toolbars and keyboard shortcuts now live under `%APPDATA%\Toon Boom Animation\Harmony 24\`.

Before upgrading, back up your scene files and the `%APPDATA%\Toon Boom Animation\Harmony 23\` folder. Install Harmony 24 Advanced alongside the previous version, then copy your custom keyboard shortcut file and workspace layout from the backed-up folder into the Harmony 24 directory. Open a copy of a representative scene to confirm rig recalculation and brush behaviour before migrating production files.

## FAQ

### Can Harmony 24 Advanced open scenes saved in Harmony 23 and earlier?

Yes, version 23 and earlier scenes open in 24, though deformation rigs undergo a one-time recalculation. Save a copy before opening production scenes to verify the result.

### Does the PSD import keep my layer groups intact?

Yes, layered PSD files imported through File > Import preserve layer groups as parent nodes in the Node view, with each visible layer becoming a drawable element.

### Where are keyboard shortcuts stored now?

Custom shortcuts and workspace layouts are stored under `%APPDATA%\Toon Boom Animation\Harmony 24\`. Copy your files from the Harmony 23 folder after installation to preserve them.

### Can I still render scenes with the command-line renderer?

Yes, the command-line renderer ships with Harmony 24 Advanced and accepts the same arguments as version 23. Batch render scripts do not need changes.
​
## Notes

Toon Boom Harmony and Toon Boom Animation are trademarks of Toon Boom Animation Inc. This page describes version 24 Advanced for Windows workstations. Feature availability and file compatibility depend on the licence tier and the release installed.

<!-- m:2b4a691f82 -->

