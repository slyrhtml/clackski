<p align="center">
<img src="docs/media/hero.png" alt="Clackski. Every keystroke, mechanical. 23 real keyboard switches and four tones, in every app, without logging a single key." width="100%">
</p>

<p align="center">
<img alt="macOS 11 or later" src="https://img.shields.io/badge/macOS-11%2B-1f2937?style=flat-square&logo=apple&logoColor=white">
<img alt="Apple silicon" src="https://img.shields.io/badge/Apple%20silicon-arm64-1f2937?style=flat-square">
<a href="https://github.com/slyrhtml/clackski/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/slyrhtml/clackski?style=flat-square&color=2bb5a0&label=release"></a>
<a href="https://github.com/slyrhtml/clackski/releases"><img alt="Total downloads across all releases" src="https://img.shields.io/github/downloads/slyrhtml/clackski/total?style=flat-square&color=1f2937&label=downloads&cacheSeconds=3600"></a>
<a href="LICENSE"><img alt="MIT licensed" src="https://img.shields.io/badge/license-MIT-1f2937?style=flat-square"></a>
<img alt="Signed and notarized" src="https://img.shields.io/badge/macOS-signed%20%26%20notarized-1f2937?style=flat-square">
<img alt="Written in Rust" src="https://img.shields.io/badge/built%20with-Rust-b7410e?style=flat-square&logo=rust&logoColor=white">
<img alt="No telemetry" src="https://img.shields.io/badge/telemetry-none-2bb5a0?style=flat-square">
</p>

<p align="center">
Clackski plays a real mechanical switch for every key you press, in any app on your Mac.<br>
Pick from 23 switches, shape the tone, and keep typing on the keyboard you already have.<br>
It is free, open source and works offline.
</p>

<p align="center">
<a href="#install"><b>Download Clackski</b></a>
&nbsp;&middot;&nbsp;
<a href="#new-in-020">What's new</a>
&nbsp;&middot;&nbsp;
<a href="#see-it">See it</a>
&nbsp;&middot;&nbsp;
<a href="#switches">Switches</a>
&nbsp;&middot;&nbsp;
<a href="#privacy">Privacy</a>
&nbsp;&middot;&nbsp;
<a href="#build-from-source">Build from source</a>
&nbsp;&middot;&nbsp;
<a href="#contributing">Contributing</a>
</p>

## Install

| Computer | Installer |
| --- | --- |
| Mac with Apple silicon, macOS 11 or later | [Clackski.dmg](https://github.com/slyrhtml/clackski/releases/latest/download/Clackski.dmg) (0.2.0) |

1. Open `Clackski.dmg` and drag **Clackski** into **Applications**.
2. Open it. macOS asks for **Input Monitoring**, which Clackski needs to know
   when a key is pressed.
3. Turn Clackski on under **System Settings → Privacy & Security → Input
   Monitoring**, then quit it and open it again.

The app is signed by DigitxlLink LLC and notarized by Apple. You can check your
download against `SHA256SUMS` on the [release page](https://github.com/slyrhtml/clackski/releases/latest)
with `shasum -a 256 ~/Downloads/Clackski.dmg`.

## New in 0.2.0

- **Updates from inside the app.** The arrow at the top of the panel turns green
  when there is a new release. Coming from 0.1.0, download this one by hand.
- **Lets your Mac sleep.** The audio output now stops after 30 seconds without a
  key and starts again on the next one.

## New in 0.1.0

<p align="center">
<img src="docs/media/release-0.1.png" alt="Clackski 0.1.0, the first release. 23 switches, 4 tones, a frosted-glass panel, signed and notarized." width="100%">
</p>

- **23 real switches**, linear, tactile and clicky, with press and release sounds.
- **Four tones:** Natural, Creamy, Thocky and Clacky.
- **A frosted-glass panel** with search, recent switches and keyboard control.
- **Signed and notarized** by DigitxlLink LLC.

## See it

Press the Dock icon or choose **Open Clackski** from the keycap in the menu bar.

<table>
<tr>
<td width="50%" valign="top">
<h3>Everything in one panel</h3>
<img src="docs/media/home.jpg" alt="The Clackski panel: recent switches, an on/off row, the volume slider and links to the other pages." width="100%">
<p>Recent switches, volume and every setting, on frosted glass.</p>
</td>
<td width="50%" valign="top">
<h3>Switches</h3>
<img src="docs/media/switches.jpg" alt="The Switches page, listing linear and tactile switches with their stem colours." width="100%">
<p>Grouped by feel. Choosing one plays it.</p>
</td>
</tr>
<tr>
<td width="50%" valign="top">
<h3>Tone and sound</h3>
<img src="docs/media/sound.jpg" alt="The Sound page with the four tones and sliders for volume, pitch, stereo width and variation." width="100%">
<p>Four tones, plus pitch, stereo width and natural variation.</p>
</td>
<td width="50%" valign="top">
<h3>Search</h3>
<img src="docs/media/search.jpg" alt="Searching for cherry lists the Cherry MX switches." width="100%">
<p>Press <kbd>⌘</kbd> <kbd>/</kbd> and find any switch or setting.</p>
</td>
</tr>
</table>

## What it does

| | |
| --- | --- |
| **Real recordings** | 23 switches, with separate sounds for pressing and releasing, and their own space, return and delete where recorded. |
| **Tones** | **Natural**, **Creamy**, **Thocky** or **Clacky**, over any switch. |
| **Sounds like a keyboard** | Each row has its own sound, keys pan left and right by position, and small random changes keep it from repeating. |
| **Low latency** | A small native mixer. Fast typing overlaps as it would on real keys. |
| **Stays out of the way** | Menu bar and Dock, open at login, and a mute shortcut that works everywhere. |
| **Your own sounds** | Drop in a folder of audio files to add a switch. |

## Switches

| Linear | Tactile | Clicky |
| --- | --- | --- |
| Alpaca | Holy Panda | SKCM Blue Alps |
| Gateron Black Ink | Topre | Kailh Box Navy |
| Gateron Red Ink | Topre Purple Hybrid | Buckling Spring (IBM Model M) |
| NovelKeys Cream | Everglide Oreo | Cherry MX Blue |
| Turquoise Tealios | Everglide Crystal Purple | Cherry MX Blue ABS |
| Cherry MX Red | Cherry MX Brown | Cherry MX Blue PBT |
| Cherry MX Black | Cherry MX Brown ABS | |
| Cherry MX Black ABS | Cherry MX Brown PBT | |
| Cherry MX Black PBT | | |

## Keys

| Keys | Where | What it does |
| --- | --- | --- |
| <kbd>⌃</kbd> <kbd>⌥</kbd> <kbd>⌘</kbd> <kbd>K</kbd> | Anywhere | Turn sounds on or off |
| <kbd>⌘</kbd> <kbd>/</kbd> | Panel | Search |
| <kbd>↑</kbd> <kbd>↓</kbd> <kbd>↩</kbd> | Panel | Move and choose |
| <kbd>←</kbd> <kbd>→</kbd> | Panel | Adjust a slider, or go back |
| <kbd>Tab</kbd> | Panel | Play a preview |
| <kbd>esc</kbd> | Panel | Close search, go back, or close |

Drag the panel by its top or bottom strip.

## Updates

Clackski looks for a new release shortly after it starts and every ten minutes.
When there is one, the arrow at the top of the panel turns green and a small
card offers it; the menu bar lists it too. Updating downloads the installer, checks that it is signed by the same developer and
notarized by Apple, replaces the app and reopens it. Nothing installs until you
choose it.

## Command line

The app's binary is also a command line tool. A running app picks up changes
within a second.

```sh
alias clackski=/Applications/Clackski.app/Contents/MacOS/clackski

clackski list                 # every switch
clackski preview topre        # hear one
clackski set switch oreo
clackski set tone creamy      # natural, creamy, thocky or clacky
clackski set volume 0.4
clackski get                  # all settings and their current values
clackski run                  # no window, using the terminal's permission
```

Settings are stored in `~/Library/Application Support/clackski/config.toml`,
which you can also edit by hand.

## Your own sound packs

Add a folder under `~/Library/Application Support/clackski/packs/`:

```text
packs/myboard/press/GENERIC.wav      required (or GENERIC_R0 … GENERIC_R4, one per row)
packs/myboard/press/SPACE.wav        optional, also ENTER and BACKSPACE
packs/myboard/release/GENERIC.wav    optional, also SPACE, ENTER and BACKSPACE
```

WAV, MP3, OGG and FLAC work. Reopen Clackski to see a new pack in the list.

## Privacy

A keyboard app should be clear about what it does with your keys.

- The listener is **read only**. It cannot change or block what you type.
- A key press is turned into a sound and discarded. Nothing is **logged, saved
  or sent** anywhere.
- No accounts or analytics. The only network use is **checking GitHub for a new
  version**, and downloading it if you choose to. Nothing about you or your
  typing is sent, though GitHub sees your IP address as with any download. Turn
  off **App → Check for updates automatically** to stop the checks.
- macOS hides typing in password fields from apps like this, so those are
  silent.

The only permission it asks for is **Input Monitoring**.

## Troubleshooting

<details>
<summary>No sound when typing</summary>

<br>

Check that Clackski is on under **Input Monitoring**, then quit and reopen it. If
it is already on and still silent, remove it from the list with the minus button
and add it again. Also check that sounds are on and the volume is up. The
**Play a preview** row works without any permission.

</details>

<details>
<summary>The window is gone</summary>

<br>

Closing it leaves Clackski running. Click the Dock icon, or choose **Open
Clackski** from the keycap in the menu bar.

</details>

## Current limits

- Apple silicon only. There is no Intel build.
- macOS only.
- The background blur uses an undocumented macOS call. If a macOS update breaks
  it, the panel is see-through without the blur.

## Build from source

You need Rust 1.92 or later and the Xcode command line tools.

```sh
./scripts/bundle.sh --install    # build and copy to /Applications
./scripts/dmg.sh                 # build dist/Clackski.dmg
./scripts/release.sh             # signed and notarized installer (maintainers)
cargo test
```

The build signs with your Developer ID or Apple Development certificate if you
have one, so the Input Monitoring permission survives rebuilds.

| Path | What's there |
| --- | --- |
| `src/` | The app |
| `assets/` | Sound packs and logo |
| `scripts/` | Build, installer, icon, banner and sound import scripts |
| `docs/media/` | Images in this README |

## Contributing

Bug reports, switch requests and pull requests are welcome. See
[CONTRIBUTING.md](CONTRIBUTING.md).

## License

The code is [MIT licensed](LICENSE). The sound recordings keep their own
licenses, below, and the Clackski name and logo are not covered by MIT. Licenses
of the Rust libraries in the app are in
[THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt).

## Credits

- Keyboard sounds from [Mechvibes](https://mechvibes.com) by Hai Nguyen,
  licensed [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Modified:
  cut into one file per key, mixed to mono and faded at the end. Used for the
  Cherry MX ABS, PBT and Red switches, Everglide Oreo and Crystal Purple, and
  Topre Purple Hybrid.
- All other switch recordings from [kbsim](https://github.com/tplai/kbsim) by
  Thomas Lai, MIT licensed.

Full licence texts are in [assets/sounds](assets/sounds). Switch and brand names
belong to their owners; Clackski is not affiliated with them.

<p align="center">Made by <b>DigitxlLink LLC</b></p>
