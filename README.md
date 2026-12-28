<div align="center">

# Afterbirth KM41

**The classic two-bass-line, two-drum-machine groove box, on Android phones and tablets.**

ReBirth RB-338 was never on Android before, only on iOS. Now it is.

<a href="https://github.com/KazMace/afterbirth-km41/releases/latest"><b>Download the Android app (APK)</b></a>

<img src="assets/ui/preview/panel_2x.png" alt="The Afterbirth KM41 panel" width="624">

Made by Kaz Mace at <a href="https://harrowtech.ai/"><b>harrowtech.ai</b></a>: apps, websites and automations built to order.

</div>

Afterbirth KM41 is an Android port of [OpenRB-338](https://github.com/pingw33n/openrb-338) by
pingw33n, with touch controls and themes by Kaz Mace. It is free, has no ads and asks for no
permissions.

- **Touch controls:** pinch to zoom from 1x to 4x, drag with two fingers to move around the panel,
  double-tap the background to see the whole panel again.
- **Pattern length:** the small Steps number to the left of each machine, with an up and a down
  arrow beside it, sets how many steps the pattern has, from 1 to 16. Pinch to zoom in on it.
- **Themes:** Classic, Spider, Purple Haze, Acid and Arctic (Options > Theme).
- **Starts with a song loaded,** so Play makes sound straight away.
- **Your own songs and mods:** connect the phone to a computer by USB and copy `.rbs` songs and
  `.rbm` mods into `Android/data/app.afterbirth.km41/files/Songs` and `.../files/Mods`; they then
  show in the File and Mods menus. The app comes with one song and the built-in kit; pingw33n's [song collection](https://github.com/pingw33n/rb-songs) and
  [mod collection](https://github.com/pingw33n/rb-mods) have many more.

### Install

1. On the phone, open the [latest release](https://github.com/KazMace/afterbirth-km41/releases/latest)
   and tap `Afterbirth-KM41.apk`.
2. Open the downloaded file. Android asks once to allow installs from your browser: allow it.
3. Tap Install. Needs Android 8.0 or newer on a 64-bit ARM phone or tablet (nearly every phone
   since 2018).

**First look:** on a phone the app opens zoomed in, so part of the panel is off screen.
Double-tap the background to see the whole panel, pinch to zoom, and drag with two fingers to
move around.

### Feedback

Found a bug or want a feature? [Open an issue](https://github.com/KazMace/afterbirth-km41/issues).
If you like the app, a star on this page helps other people find it.

Want an app of your own built? Ask at [harrowtech.ai](https://harrowtech.ai/).

### Licence and credit

GPL-3.0, the same as OpenRB-338: this repository is the complete source of the app
(`scripts/android-apk.sh` builds the APK). The audio engine, the panel and everything below this
line are pingw33n's work; the Android port, the touch controls and the themes are the additions
here.

---

<p align="center">
  <img src="assets/readme/logo.gif" alt="OpenRB-338" width="378">
</p>

<div align="center">

# OpenRB-338

</div>

<p align="center">
  <a href="https://github.com/pingw33n/openrb-338/releases"><b>Download</b></a> ·
  <a href="assets/readme/screenshot.png"><b>Screenshot</b></a> ·
  <a href="https://github.com/pingw33n/rb-songs"><b>Song collection</b></a> ·
  <a href="https://github.com/pingw33n/rb-mods"><b>Mod collection</b></a>
</p>

OpenRB-338 is a reimplementation of [ReBirth RB-338](https://en.wikipedia.org/wiki/ReBirth_RB-338),
the 1997 software synth of two TB-303 bass lines, a TR-808 and a TR-909, for today's macOS, Linux
and Windows.

## Features

- **Sounds exactly like the original.** The audio engine was rebuilt from ReBirth 2.01 to the
  bit. A song's exported loop equals the original's "Export Loop as Audio File" byte for byte. This
  is tested on 1,268 songs of the song collection, 531 of them on 43 third-party mods, and on a
  175-render reference corpus.
- **The whole machine on screen:** the two 303s, the 808 and the 909, the mixer, the delay,
  distortion, PCF and compressor, with pattern and song mode, the loop, shuffle and recording.
- **A scalable vector-graphics panel** that stays sharp at any window size and pixel density.
- **Songs:** opens ReBirth 2.x songs (`.rbs`, RBS 4.0 to 4.2) and ReBirth 1.x songs, and saves
  RBS 4.2 files that the original opens. File > Info shows and edits the song's title, text, web
  page and copyright.
- **Mods:** plays the drum samples of ReBirth mods (`.rbm`), chosen per song, with the mod's
  startup sound. The standard kit is built in, so no file of the original is needed.
- **Audio export** of the loop to WAV, FLAC or Ogg Vorbis.
- **Plays from the computer keyboard:** program the synths and select patterns without a mouse
  (Help > Keyboard Shortcuts).
- **`orb`, a command-line tool,** to work with songs and mods from the terminal:
  - `orb render`: render a song's loop to WAV, FLAC or Ogg, far faster than real time (a
    five-minute song takes about a second and a half);
  - `orb play`: play a song without the UI;
  - `orb info`: print a song's facts (format, title, mod, tempo, loop), also as JSON;
  - `orb mod`: recrypt mods, and unpack a mod to a folder or pack one from it.
- **Packages** for macOS (Apple silicon and Intel), Windows (x64 and ARM64) and Linux (x86_64 and
  ARM64).

## Not implemented

- MIDI, VST and ReWire. OpenRB-338 is a standalone application only, with no MIDI input or sync.
- Mod themes: a mod changes the drum sounds, not the look of the panel.
- The original's Edit menu functions on patterns (copy, paste, clear, shift, randomize and the
  like), and undo.
- The original's preferences and its Windows menu.
- Export to AIFF (use WAV, FLAC or Ogg).

## Quick start

1. **Download** the package for your system and CPU from
   [Releases](https://github.com/pingw33n/openrb-338/releases):

   | System | File |
   |---|---|
   | macOS, Apple silicon | `OpenRB-338-<version>-aarch64-apple-darwin.dmg` |
   | macOS, Intel | `OpenRB-338-<version>-x86_64-apple-darwin.dmg` |
   | Windows, x64 | `OpenRB-338-<version>-x64-setup.exe` |
   | Windows, ARM64 | `OpenRB-338-<version>-arm64-setup.exe` |
   | Linux, x86_64 | `OpenRB-338-<version>-x86_64.AppImage` |
   | Linux, ARM64 | `OpenRB-338-<version>-aarch64.AppImage` |

   Plain archives (`.tar.gz`, or `.zip` on Windows) with the two binaries are there too.

2. **Install it.**
   - macOS: open the `.dmg` and drag OpenRB-338 to Applications.
   - Windows: run the installer. It can add `orb` to the PATH.
   - Linux: make the AppImage executable (`chmod +x OpenRB-338-*.AppImage`).

3. **Optionally, get songs and mods:** download the
   [song collection](https://github.com/pingw33n/rb-songs) and the
   [mod collection](https://github.com/pingw33n/rb-mods), and unpack them anywhere.

4. **Run OpenRB-338.** The binaries are not signed, so the first start needs your permission:
   - **macOS:** the first launch is refused. Open System Settings > Privacy & Security, click
     "Open Anyway" next to OpenRB-338, and confirm. On macOS 14 and older, right-click the app >
     Open > Open works too. Or, in Terminal: `xattr -dr com.apple.quarantine
     /Applications/OpenRB-338.app`.
   - **Windows:** SmartScreen says "Windows protected your PC". Click "More info", then
     "Run anyway".
   - **Linux:** nothing more. If the AppImage does not start because FUSE is missing, install
     `libfuse2` or run it with `--appimage-extract-and-run`.

5. **Point it at your songs and mods.**
   - **Songs:** File > Open... opens the file browser. Go to the folder of your songs and click
     "Use as songs folder", so the browser starts there next time. Then open a song (`.rbs`).
   - **Mods:** Mods > Choose file... opens the browser on mods. Go to your mods folder and click
     "Use as mods folder". The Mods menu then lists every mod in it, and a song finds its mod
     there by name. Mods must be recrypted to load (see below); the mods of the mod collection
     already are.

6. **Play:** press Play, or Space.

## Making mods work in OpenRB-338

The mods of the [mod collection](https://github.com/pingw33n/rb-mods) already work: open them
as they are.

Other mods need one step first. A ReBirth mod's samples are encrypted with a key that ReBirth
reads from `RB20FUL.DAT`, a file on the ReBirth CD. Instead of making you keep that file around,
OpenRB-338 carries the small part of the key that mods use, and needs mods re-encrypted with that
part. `orb mod recrypt` does this:

```sh
# one mod
orb mod recrypt --rb20ful RB20FUL.DAT MyMod.rbm -o MyMod-recrypted.rbm

# every mod of a folder, into another folder
orb mod recrypt --rb20ful RB20FUL.DAT ~/Mods -o ~/Mods-recrypted

# the key read straight from the ReBirth CD image
orb mod recrypt --iso "ReBirth.iso" ~/Mods -o ~/Mods-recrypted
```

Recrypting changes nothing else in the mod: its samples, panel pictures and text stay as they
were. The recrypted file is still a complete mod, and the original ReBirth opens it as before.
`RB20FUL.DAT` must be the one of the 2001 reissue CD (its checksum is checked). A mod that is
already recrypted is only checked and copied.

## Building

See [docs/building.md](docs/building.md).

## License

OpenRB-338 is free software under the [GNU General Public License v3.0](LICENSE) (GPL-3.0-only).
Copyright (C) 2026 the OpenRB-338 authors.

ReBirth RB-338 is a trademark of Propellerhead Software (now Reason Studios). OpenRB-338 is not
affiliated with or endorsed by them. The built-in standard kit (`assets/Standard.rbm`) holds
ReBirth's own drum samples and panel pictures. See [assets/README.md](assets/README.md).
