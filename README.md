<h1 align="center">Simplify3d - 3D Print Slicing and Job Preparation on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat&labelColor=555" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-ff8c00?style=flat&labelColor=555" alt="Release 2026"></p>

<p align="center"><i>Simplify3d - 3D slicer, multi-extruder printing, variable settings, G-code preparation</i></p>

<p align="center"><img src="./assets/cover.png" alt="Simplify3d on Windows, reference page banner" width="100%"></p>

<h2 align="center">Windows Install Guide</h2>

<p align="center">
  <a href="https://birdfreenorth1994.github.io/simplify3d/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Simplify3d

Simplify3d is a commercial 3D printing slicer by Simplify3D, LLC. It converts STL, OBJ, and 3MF models into printer-ready G-code, with per-model process settings, multi-extruder configuration, and manual support generation, running as a native Windows application.

## Requirements
​
| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or higher |
| RAM | 4 GB | 8 GB or more |
| GPU | OpenGL 2.0 capable | Dedicated GPU with OpenGL 3.3 |
| Storage | 500 MB free | 1 GB SSD free |
| Printers | Single-extruder FFF | Multi-extruder FFF with USB or SD transfer |

## Recipes

### Recipe 1: Slice a model for a first print

Get from an imported model to a saved G-code file.

1. Open the model with File > Import and select your STL or OBJ file.
2. Pick your printer in the Machine dropdown, then click Edit Process Settings.
3. Set layer height, infill percentage, and temperatures on the Process tab.
4. Click Prepare to Slice, then review the toolpath preview layer by layer.
5. Save the output with File > Export G-Code and copy it to your printer's SD card.

**Gotcha:** Model orientation on the bed affects supports and strength, so rotate it before slicing, not after.

### Recipe 2: Assign different processes to separate models

Print one part fine and another coarse in a single job.

1. Import both models and place them side by side on the bed.
2. Open the Processes panel and click Add to create a second process.
3. Select each process and set the models it applies to plus its layer height and speed.
4. Click Prepare to Slice and confirm the process split in the preview.

**Gotcha:** Overlapping process heights across models can force toolpath ordering changes, so check the preview for unexpected layer ranges.

### Recipe 3: Generate and tune manual supports

Add supports where automatic placement misses overhangs.

1. Open Tools > Generate Support Material and choose the automatic option first.
2. Switch to the Supports tab, then click Add New Support to place manual columns.
3. Adjust the overhang angle threshold and pillar resolution in the support settings.
4. Slice and inspect support contact points in the preview before exporting.

**Gotcha:** Supports placed on top of the model's own top surfaces can fuse to the print, so keep pillars on the bed build plate where possible.

### Recipe 4: Configure a dual-extruder machine

Set up two extruders with distinct materials or support filament.

1. Open Tools > Machine Definition and pick or create a dual-extruder profile.
2. Set the nozzle offsets and each extruder's tool number in the machine settings.
3. Create two processes, each with a different extruder assigned on the Extruder tab.
4. Assign models to extruder groups via the model's Extruder setting, then slice.
​
**Gotcha:** A wrong nozzle offset causes layers to shift at tool changes, so verify the offset values against your printer's calibration.

### Recipe 5: Use variable settings for height ranges

Change speed, temperature, or infill only within one band of layers.

1. Open Edit Process Settings and go to the Advanced or Layer tab.
2. Click Add Variable Setting and choose the parameter, such as Speed.
3. Set the Z range in millimeters for the change, then confirm the range in the list.
4. Slice and step through the layer preview to verify the change took effect.

**Gotcha:** Ranges must match actual layer Z heights, so use layer view to find the exact boundary layer before entering values.

### Recipe 6: Send a job directly over USB

Print without moving an SD card between machines.

1. Connect the printer via USB and confirm the correct port under Tools > Machine Control.
2. Use the Machine Control Panel to home axes and set temperatures for a test.
3. Open File > Print or the USB print option in the toolbar, then choose your sliced file.
4. Monitor progress in the Machine Control Panel and adjust the flow multiplier if needed.

**Gotcha:** USB serial connections are slow for large files and can drop out, so use SD transfer for jobs over a few hours.

## FAQ

### How do I keep my profile settings when switching printers?

Export your process and machine via File > Export Settings as an FFF file, then import it on the other machine or profile through File > Import Settings.

### Can Simplify3d open 3MF and OBJ files as well as STL?

Yes, the import dialog accepts STL, OBJ, and 3MF, and multi-body 3MF files load each part as a separate model that you can delete or reassign.
​
### Where do I edit the start and end G-code?

Open Edit Process Settings and go to the Scripts tab. The starting and ending scripts live there, and the machine definition also holds tool-change scripts.

### Why does my preview show the model outside the build volume?

The printer profile's build dimensions do not match the model position. Fix the bed size under Tools > Machine Definition, or use Arrange to re-center all models on the plate.

## Notes

Simplify3D and Simplify3d are trademarks of Simplify3D, LLC. This page is an independent guide and is not affiliated with or endorsed by the vendor. Feature names, dialogs, and file formats reflect the Windows release described here and may change between versions.

<!-- m:ee4483d981 -->
