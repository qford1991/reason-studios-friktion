<h1 align="center">Reason Studios Friktion - Bowed String Physical Modeling Instrument on Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2b8a3e?style=flat&labelColor=24292e" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-166534?style=flat&labelColor=24292e" alt="Version 2026"></p>

<p align="center"><i>Reason Studios Friktion - bowed string modeling, physical modeling synthesizer, string ensemble VST, per-string excitation</i></p>

<p align="center"><img src="./assets/cover.png" alt="Reason Studios Friktion on Windows, reference page banner" width="100%"></p>

<h2 align="center">Setup Button</h2>
​
<p align="center">
  <a href="https://qford1991.github.io/reason-studios-friktion/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added per-string bow pressure curves in the Excitation tab, with drawable envelopes that follow MIDI velocity across all four strings independently.
* Fixed a resonance body editor crash that occurred when loading .fkt body patches saved on Windows with non-ASCII characters in the folder path.
* Improved voice allocation so that 16-string ensemble patches hold steady CPU load during sustained legato passages on multi-core systems.
* Removed the legacy 32-bit VST2 build from the installer package; only VST3 and standalone targets are deployed now.
* Updated the bundled FFmpeg-based audio preview module to 6.1.1, resolving intermittent crackle when auditioning body impulse responses.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-18 | Per-string pressure curves, body editor crash fix, VST2 removal |
| 2026.1 | 2026-01-22 | Body impulse browser, ensemble voice rebalance, host automation fixes |
| 2025.4 | 2025-11-06 | Bow noise shaping, .fkt patch format, dark theme for editor |
| 2025.3 | 2025-09-17 | MIDI CC remapping, string damping controls, startup time reduced |
| 2025.2 | 2025-07-29 | Resonance body presets, arco and pizzicato modes, DPI scaling |

## Core features

* Physical string model with four independently excited strings, each with its own bow position, pressure, and friction response.
* Resonance body editor with adjustable plate size, wood material, and cavity depth, saved as .fkt body patches.
* Bow excitation controls covering bow speed, pressure, and contact point, mapped to velocity and aftertouch.
* Articulation modes for arco, pizzicato, col legno, and spiccato, switchable per note via keyswitches.
* Ensemble mode that stacks up to 16 modeled strings with per-voice detune and timing spread.
* Body impulse response browser with audition preview and drag-in support for user-recorded cavities.
* VST3 and standalone Windows targets with full MIDI CC learn and host tempo sync for modulated parameters.
* Built-in stereo room reverb tuned to the body model, bypassable per patch.

## Migration from previous versions

Version 2026.2 drops the 32-bit VST2 target and moves all patch data to the .fkt container introduced in 2025.4. Patches saved before 2025.4 still load, but their body settings are converted on first open and cannot be written back to the old format. The preferences file moved from `%APPDATA%\ReasonStudios\Friktion\config.ini` to `%APPDATA%\ReasonStudios\Friktion\2026\config.ini`, and custom MIDI CC maps from 2025.x are not read automatically.

Before upgrading, open Friktion 2025.x and export your body patches and MIDI CC maps from the File menu, then copy the old `config.ini` to a backup folder outside `%APPDATA%`. Install 2026.2 over the existing installation, launch the standalone app once so it creates the new 2026 folder, then use File > Import Legacy Settings to pull the exported CC maps across. Body patches can be dragged from the backup folder into the body browser.

## FAQ

### Why did my saved ensemble patch lose its detune spread after updating?

Ensemble detune is now stored per voice rather than as a single global offset. Patches written in 2025.x load with the spread applied to voice one only, so open the Ensemble tab and redistribute the detune across voices, then re-save the patch.

### Does the resonance body editor support my own recorded impulse responses?

Yes. Record a short impulse in a room or body you want to model, trim it to a mono WAV under two seconds, and drag the file into the body browser. Friktion converts it into an .fkt body patch and lists it alongside the factory cavities.

### Can I use Friktion keyswitches on a separate MIDI channel from the played notes?

Keyswitches are read from the same channel as the note input by default. In Settings > MIDI you can assign a dedicated keyswitch channel, which lets you hold articulations on a controller while playing strings on another track.

### What happens to my 32-bit host projects now that the VST2 build is gone?

Projects that referenced the 32-bit VST2 will report a missing plugin on load. Install the VST3 build, then use your host's plugin replacement dialog to map the old Friktion entry to the VST3 version. Parameter values and patches carry over because both formats read the same .fkt files.

## Notes

Reason Studios and Friktion are trademarks of Reason Studios AB. This page documents Windows builds and is not affiliated with or endorsed by Reason Studios AB. Plugin formats, patch compatibility, and installer contents are subject to change between releases.

<!-- m:39fdfaf926 -->

