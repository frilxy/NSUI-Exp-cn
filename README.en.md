<div align="center">

<img src="desktop/src-tauri/icons/128x128@2x.png" width="112" alt="NSUI-Exp icon">

# NSUI-Exp

**Turn your retro games into installable titles (CIA) for the Nintendo 3DS.**

A continuation of *New Super Ultimate Injector for 3DS* (beta 27) by **Asdolo**, rewritten from scratch in Rust.

[**Open in your browser**](https://nsui-exp-web.vercel.app) · [**Download for Windows, Linux and Mac**](https://github.com/muguiwara23/NSUI-Exp/releases/tag/escritorio)

[Español](README.md) · **English**

<img src="docs/img/en/biblioteca.webp" alt="Project library with one card per console">

</div>

> [!IMPORTANT]
> **Only use your own ROMs, dumped from original games you own. We do not support piracy.**
> NSUI-Exp does not include games, download them or tell you where to find them. Please don't ask for or share ROMs in this repository.

## What it does

- **12 platforms and 54 methods**: Virtual Console, RetroArch and emulators made for the 3DS.
- **Automatic icon and 3D banner**, using each game's box art and title screen.
- **Automatic backgrounds** around the game, made from its own box art.
- **Color palettes** for Game Boy, previewed on a real screenshot of the game.
- **Dark Filter**, to go easier on your eyes.
- **Patches**: it helps you find them, applies them and, if one adds color to a Game Boy game, switches the project for you.
- **Project library**: saves your work and generates several CIAs at once.
- **Wi-Fi install** through FBI, from the desktop version.
- **Everything stays on your device**: ROMs, projects and CIAs are never uploaded to a server.

## How to use it

1. Drag the ROM of your original game into the library. The program detects the console and looks for the box art.
2. Check the name, icon and banner, and choose a method.
3. Click **Generate CIA**.
4. Install it on your 3DS with FBI: from the SD card, or with **Install on 3DS** in the desktop version.

<img src="docs/img/en/editor.webp" alt="Game Boy Advance game in the editor, with a preview of its icon and 3D banner">

## Automatic backgrounds

The empty space around the game is filled with a background made from its box art or title screen. There are four styles,
and you can also upload your own 400×240 image.

| Pixel | Blurred box art |
| :---: | :---: |
| <img src="docs/img/fondo-pixel.webp" alt="Pixel background"> | <img src="docs/img/fondo-desenfoque.webp" alt="Blurred box art background"> |
| **Pattern in the game's colors** | **Box art on the sides** |
| <img src="docs/img/fondo-patron.webp" alt="Pattern background"> | <img src="docs/img/fondo-lados.webp" alt="Background with the box art on the sides"> |

The editor shows how the top and bottom screens will look before you create the CIA. On the Game Boy and Game Boy Color Virtual
Console, the frame or background appears when you open the game while holding SELECT or START; when you open it normally, the
sides stay black.

<img src="docs/img/en/fondo.webp" alt="Preview of the pixel background in the editor">

## Color palettes for Game Boy

Black and white games can be colored. Each palette is shown on a screenshot of the game, and the program warns you if it is
very bright or if its shades are hard to tell apart.

<img src="docs/img/en/paletas.webp" alt="Suggested palettes for a game, painted on a screenshot">

- Palettes taken from the box art, the ones Nintendo assigned on Game Boy Color and Super Game Boy, and those of the original screens.
- A set of palettes that are **easy on the eyes**, two of them inverted for playing at night.
- Your own: paste a Lospec link, type the colors or load a `.hex`, `.gpl` or `.pal` file.
- A **Dark Filter** with three levels that can be combined with any palette.

<img src="docs/img/en/paletas-suaves.webp" alt="Palettes that are easy on the eyes, with the Dark Filter set to medium">

## Patches

Fan-made translations, color versions and improvements, without needing another program.

<img src="docs/img/en/parches.webp" alt="Patch finder with a notice that a patch arrived in Downloads">

- **Search** Google for patches on romhacking.net and romhack.ing, by game name or by your ROM's fingerprint (CRC32).
- **Recommendations**: color patches for 32 Game Boy games.
- **Spotted when downloaded** (desktop): when a patch reaches your Downloads folder, the program asks whether to apply it.
- **Formats:** IPS, BPS, UPS, APS and xdelta, also inside a `.zip`.
- Your original ROM is not modified: the patch is applied to the copy that goes inside the CIA.

## Consoles and methods

| Console | Methods |
| --- | --- |
| Game Boy and Game Boy Color | Virtual Console (standard, link cable and alternative), Gambatte, TGB Dual |
| Game Boy Advance | Virtual Console, mGBA 0.11 without RetroArch, mGBA, gpSP |
| NES / Famicom | Virtual Console (standard and alternative), VirtuaNES, FCEUmm, QuickNES, Nestopia |
| Famicom Disk System | Virtual Console, VirtuaNES, FCEUmm, Nestopia |
| SNES / Super Famicom | Virtual Console (New 3DS only), Snes9x for Old 3DS, PocketSNES, CATSFC, CATSFC Plus |
| Mega Drive / Genesis | PicoDrive, Genesis Plus GX |
| Game Gear | Virtual Console |
| PC Engine / TurboGrafx-16 | Virtual Console (HuCard only, no CD) |
| PlayStation | PSX3D (BreadBox), with single-file CHD, PBP or ISO |
| Arcade | CPS1, CPS2 and Neo Geo with FB Alpha; Neo Geo with neo3ds, recommended on Old 3DS |
| Website | Shortcut that opens a page in the 3DS browser |

Most RetroArch cores come in two versions: NSUI's original one and RetroArch 1.22, which is newer and still being tested.
The program tells you which methods suit an Old 3DS and which suit a New 3DS.

| Neo Geo | PlayStation |
| :---: | :---: |
| <img src="docs/img/en/arcade.webp" alt="Metal Slug 3 in the editor"> | <img src="docs/img/en/ps1.webp" alt="A PlayStation game in the editor"> |

## Languages

Spanish, English, Japanese and Simplified Chinese. Switch between them from the top bar.

| Español | 日本語 | 简体中文 |
| :---: | :---: | :---: |
| <img src="docs/img/idioma-es.webp" alt="Interface in Spanish"> | <img src="docs/img/idioma-ja.webp" alt="Interface in Japanese"> | <img src="docs/img/idioma-zh.webp" alt="Interface in Chinese"> |

The Chinese translation, the language system and the Chinese Virtual Console menu are by
[frilxy](https://github.com/frilxy/NSUI-Exp-cn).

## Installing the desktop version

1. Download the `.zip` for your system from [Releases](https://github.com/muguiwara23/NSUI-Exp/releases/tag/escritorio).
2. Extract the **whole** file.
3. Open NSUI-Exp. On Windows and Linux, keep the `recursos` folder next to the program; on Mac it is already inside the app.

## Status

**Being tested:** the RetroArch 1.22 methods, mGBA 0.11, Game Gear, PC Engine, Arcade, automatic backgrounds, palettes, the
Dark Filter and color patches. **Still to come:** Video, and PlayStation games with several files.

If something fails, open an [issue](https://github.com/muguiwara23/NSUI-Exp/issues) with the console, the method, your 3DS
model and a photo of the screen.

## Credits

- **Asdolo**: New Super Ultimate Injector, the Game Gear and PC Engine injectors, Ultimate Web Forwarder and
  [gba-sleephack](https://github.com/asdolo/gba-sleephack). The bases, templates and databases come from their work.
- **frilxy**: Chinese translation and language system.
- **endrift** and contributors: [mGBA](https://github.com/mgba-emu/mgba) (MPL 2.0).
- **zzcx88** and contributors: [neo3ds](https://github.com/zzcx88/neo3ds) (**GPL-2.0, non-commercial use only**).
- **BreadChaser**: PSX3D and BreadBox.
- **Marc Robledo**: RomPatcher.js, the reference for patch formats.
- **libretro**: RetroArch, its cores, the box art and the screenshots.
- **devkitPro**, **3DSGuy / profi200**, **dnasdw** and **Steveice10**: 3DS tools and formats.

The full list is in the program, under **Help → About NSUI-Exp**.

This is a fan project, not affiliated with Nintendo or the owners of the games. Game names and images belong to their owners
and are shown only as examples.

---

## Technical information

<details>
<summary><b>Repository structure</b></summary>

| Folder | Contents |
| --- | --- |
| `reference/csharp/` | Decompiled NSUI beta 27 plus the "exp" fixes (C#, .NET 4.8), used as the reference |
| `oracle/` | Test cases and expected hashes generated with the reference |
| `crates/nsui-formats` | 3DS formats: CIA, NCCH, ExeFS, RomFS, SMDH, LZ11, textures, banner |
| `crates/nsui-core` | Engine: bases, Virtual Console, RetroArch, VirtuaNES, Snes9x, icons and banners |
| `crates/nsui-neo3ds` | Neo Geo converter for neo3ds (**GPL-2.0, non-commercial use only**) |
| `crates/nsui-cli` | `nsui-exp`, the command line tool |
| `crates/nsui-wasm` | WebAssembly bridge for the web version |
| `web/` | Svelte 5 interface |
| `desktop/` | Tauri 2 app with the same interface |
| `recursos/` | CIA bases, databases and templates, with `manifest.json` |
| `tools/`, `scripts/` | Utilities and build scripts |

</details>

<details>
<summary><b>Repository rules</b></summary>

- **Never** upload ROMs, console BIOS files, game CIAs or executables (see `.gitignore`).
- No personal data (paths, computer name, user name) goes into binaries or CIAs.

</details>

<details>
<summary><b>How the engine was checked</b></summary>

- GBA (Virtual Console, mGBA, gpSP): all 7 reference cases come out **identical** to NSUI beta 27
  (`cargo run --release -p nsui-core --example oracle_gba`). Tested on an Old 3DS.
- `cargo run --release -p nsui-core --example todas` builds one CIA with each method.
- GBA sleep and reset: a port of gba-sleephack, byte-for-byte identical to Asdolo's tool (15/15 cases).
- Patches: compared against RomPatcher.js and xdelta3, except APS.

</details>

<details>
<summary><b>Command line</b></summary>

```text
nsui-exp crear --rom GAME --recursos recursos [--metodo ID] [--icono img] [--banner img] ...
nsui-exp info FILE.cia
nsui-exp vista FILE.cia FOLDER
```

The options are in Spanish. `--recursos` points to the `recursos` folder or any folder with those files.

</details>

<details>
<summary><b>Translations</b></summary>

The dictionary keys (`web/src/lib/traducciones*.js`) are the Spanish texts; anything missing is shown in Spanish.

</details>

<details>
<summary><b>Building the C# reference</b></summary>

```bash
scripts/build-reference.sh "/path/New Super Ultimate Injector for 3DS.exe"   # the original beta 27 .exe
```

Requires dotnet SDK 8 and mono-devel (.NET 4.8 reference assemblies). The build is reproducible.

</details>
