<h1 align="center">Fontlab 8 - Professional Font Editor and Type Design Tool on Windows 10/11</h1>

<p align="center"><i>Fontlab 8 is a desktop application for drawing, editing, and producing fonts, built by Fontlab for professional type designers and font studios. It carries a font project from early sketches through outlines, spacing, and export, and it brings variable font design, hinting, and OpenType feature work into the same workspace.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-6f42c1?style=flat" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Fontlab 8 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://niwojcik.github.io/fontlab-8/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Fontlab 8

Fontlab 8 is a font editor and type design environment from Fontlab, the company that has been making font software for decades. It sits in the same category as Glyphs and RoboFont, but it is notable for combining drawing tools, interpolation, hinting, and OpenType feature writing in one Windows application rather than splitting them across separate programs. The workspace is built around a glyph window, a font window that maps every character, and panels for metrics, layers, and features.

The program was made for people who ship fonts: independent type designers, small studios, and in-house teams producing brand typefaces. On Windows it opens and saves the common font project formats, including VFJ, UFO, and designspace sources, and it reads and writes compiled OTF, TTF, and variable font binaries. It fits comfortably next to a vector editor or a browser preview tab, since its role is specifically to turn drawings and spacing decisions into installed fonts that render correctly everywhere.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit (version 1809 or later) | Windows 11 64-bit, current release |
| CPU | Dual-core 2.0 GHz | Quad-core 2.5 GHz or faster |
| RAM | 8 GB | 16 GB or more |
| GPU or network | DirectX 11 capable GPU, internet for activation | Dedicated GPU, stable broadband for licensing checks |
| Storage | 1 GB free space | 5 GB free on an SSD for source files and exports |
| Font project size | Single-weight projects up to 1,000 glyphs | Multi-weight and variable projects with several thousand glyphs |

## What It Does

* Draws and edits glyph outlines with bezier and node tools, including curve cleanup and contour operations.
* Interpolates compatible masters to generate intermediate weights and produces variable font axes from those sources.
* Manages spacing and kerning with sidebearings, metric guides, and a kerning panel that previews text live.
* Writes OpenType feature code and compiles it into the exported font.
* Adds PostScript and TrueType hinting so small sizes render cleanly on screen.
* Runs quality checks that flag overlapping contours, open paths, missing anchors, and metric mismatches.
* Exports OTF, TTF, and variable font binaries and installs a preview copy for testing in other applications.

## Why It's Useful

If you have ever tried to fix a single bad glyph in a purchased font, you know the problem: most tools only let you use the font, not open it and change it. Fontlab 8 opens the source, lets you nudge the outline or correct a sidebearing, and re-exports without rebuilding the whole typeface from scratch. That alone saves hours when a client asks for one character to be adjusted.

The slower part of type design is rarely the drawing. It is the repeated work of keeping masters compatible, spacing hundreds of glyphs consistently, and checking that every accented character lines up. Fontlab 8 handles the interpolation and kerning math so a weight change propagates across the family instead of being redone by hand, and its validation pass catches the mismatches before a customer does.

There is also a production risk that this kind of tool removes. A font that looks fine in the editor can still fail in a browser or on a printer because a contour is open or a feature is miscompiled. Building the binary inside Fontlab 8, then installing the preview and checking it in real text, turns that into a five-minute check rather than a support ticket after release.

## Getting Started

1. Download the Fontlab 8 installer from the Fontlab site, run it, and activate the license with the account or key you received.
2. Open Fontlab 8 and choose File > New Font to start a blank project, or File > Open to load an existing VFJ, UFO, or designspace file.
3. Go to Font > Font Info and set the family name, style name, units per em, and the vertical metrics before drawing anything.
4. Open the glyph window for a letter such as "n" and draw or import its outline with the pen and node tools.
5. Switch to the font window, add the characters you need, and use the metrics and kerning panels to set spacing across a sample text string.
6. Choose File > Export Font, pick OTF or TTF, and install the exported file to confirm it appears and renders correctly in another application.

## Common Tasks

**Build a variable font from two masters.** Open the font window, add a Light and a Bold master through File > New Master, draw or import both, and check that contours are compatible. Then open the interpolation panel, name the axis and its range, and export the variable font from the export dialog.

**Fix bad spacing in an existing font.** Select all glyphs in the font window, open the metrics panel, and adjust sidebearings against the preview string. Use the kerning panel to add pairs, then export and install the font to check it in real paragraph text.

**Add OpenType features.** Open the features panel, create a feature file for ligatures or stylistic alternates, and reference the glyphs by name. Compile the feature inside Fontlab 8 and test the result by typing the trigger sequence in the preview.

**Run a pre-release check.** Open the validation panel and review the flagged glyphs for open contours, overlaps, and missing anchors. Fix each item, re-run the check, then export the final binaries for the whole weight range.

## FAQ

### Can Fontlab 8 open fonts I did not create?
Yes, it opens common source formats such as VFJ, UFO, and designspace files, and it can import compiled OTF and TTF fonts for editing. Some commercial fonts restrict modification by license, so check the terms before changing someone else's file.

### Does Fontlab 8 support variable fonts end to end?
It does. You define axes, keep masters compatible, and export a variable font binary directly, with interpolation handled inside the same project as your static weights.

### Can I test an exported font without leaving Fontlab 8?
You can install a preview copy from the export step and verify it in another application on the same machine. The editor also has a text preview for checking spacing and features before you export.

### What file formats does it export?
It exports OTF, TTF, and variable font binaries, and it saves project files in VFJ and UFO formats so work can continue in other tools. Designspace files are supported for multi-source projects.

## Notes

Fontlab is a trademark of Fontlab Ltd. Fontlab 8 is a commercial product sold and licensed by Fontlab; this page is an independent description and is not affiliated with the vendor. Windows is a trademark of Microsoft Corporation.