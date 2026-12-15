<h1 align="center">Topaz JPEG To Raw AI - JPEG to RAW Image Converter on Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Active-2b8a3e?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-3fb950?style=flat" alt="Version 2026"></p>

<p align="center"><i>Topaz JPEG To Raw AI - JPEG to RAW converter, DNG export, 16-bit TIFF, photo editing workflow</i></p>

<p align="center"><img src="./assets/cover.png" alt="Topaz JPEG To Raw AI on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">⚙️ Click to Install</h2>

<p align="center">
  <a href="https://daniel-dutta.github.io/topaz-jpeg-to-raw-ai/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a batch queue panel that keeps conversion settings per file group when 200 or more JPEGs are loaded at once.
* Fixed an issue where exported DNG files lost their embedded color profile after the source JPEG had been re-saved in Windows Photos.
* Improved 16-bit TIFF export speed by roughly 30 percent on machines with four or more CPU cores.
* Updated the bundled RAW codec library to a newer release for wider camera profile coverage in the output dialog.
* Removed the legacy 8-bit TIFF output option from the Export menu; 16-bit TIFF and DNG remain available.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 5.4.2 | 2026-02-11 | Batch queue panel, faster 16-bit TIFF export, DNG color profile fix |
| 5.4.0 | 2026-01-14 | Per-group settings, new RAW codec library, updated output dialog |
| 5.3.1 | 2025-11-20 | Fixed crash on multi-page TIFF sources, corrected EXIF copy |
| 5.3.0 | 2025-10-02 | Recursive folder scan, PNG input support, progress bar rework |
| 5.2.4 | 2025-08-19 | Reduced memory use on large batches, sidebar layout fix |

## Core features

* Convert JPEG photos into DNG and 16-bit TIFF files that open directly in Lightroom, Capture One, and Photoshop.
* Recover tonal detail and reduce JPEG compression artifacts during conversion.
* Process whole folders and nested subfolders with a single queue run.
* Carry over EXIF, IPTC, and GPS metadata from the source JPEG into the exported file.
* Choose output bit depth, color space, and destination naming pattern before each run.
* Preview the converted result at 100 percent zoom before writing anything to disk.
* Run offline with no account sign-in required after activation.

## Migration from previous versions

Version 5 moves conversion presets out of the registry and into a single JSON file under `%APPDATA%\Topaz Labs\JPEG To Raw AI\presets`. The old 8-bit TIFF output path is gone, so any batch job or shortcut that targets it will fail until the output type is set to 16-bit TIFF or DNG. Custom queue order saved in version 4 is not carried forward and is rebuilt from alphabetical order on first launch.

Before upgrading, open version 4 and export your presets from the Settings menu to a folder outside Program Files. Install version 5, then choose Import Presets and point it at that exported file. Keep the version 4 installer until you have confirmed a test conversion succeeds with the new output settings.

## FAQ

### Does the converter write a true RAW file or a linear DNG?

Exports are linear DNG files, which most RAW editors treat like native camera files. They carry full 16-bit depth and can be re-edited without re-running the conversion.

### Can I convert a folder while another batch is already running?
​
Only one batch runs at a time. Adding a second folder while a job is active appends it to the existing queue rather than starting a parallel process.

### Where does the EXIF data end up in the output file?

Camera model, exposure, and GPS tags are copied into the DNG container. Maker notes that the source JPEG did not contain are left empty rather than synthesized.

### Does the window handle need to stay open during a long batch?

No. The queue continues in the background from the system tray, and the progress notification reappears when you reopen the window.

## Notes

Topaz JPEG To Raw AI is published by Topaz Labs LLC. Windows and Lightroom are trademarks of their respective owners. Feature availability and export formats depend on the installed build; check the in-app About dialog for the exact version.

<!-- m:2aa3d69772 -->
