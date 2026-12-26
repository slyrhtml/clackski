# Clackski

Clackski plays recorded mechanical keyboard sounds as you type on your Mac. Pick a switch once and use it across apps. The space bar, Return key and key releases have their own sounds where the recordings include them.

**[Download for Apple silicon](https://github.com/slyrhtml/clackski/releases/latest/download/Clackski.dmg)** · macOS 11 or later · [Release notes](https://github.com/slyrhtml/clackski/releases/latest)

[![Clackski’s switch picker beside waveforms of the same nine keystrokes on Cherry MX Red, Holy Panda and Kailh Box Navy.](docs/media/switch-samples.webp)](docs/media/switches.jpg)

**[Download the 7-second sound comparison (WAV)](docs/media/switch-comparison.wav?raw=true)** to hear Cherry MX Red first, Holy Panda second and Kailh Box Navy last. Each plays the same nine keys, including Space, Delete and Return.

## Install

1. Open the downloaded `Clackski.dmg`, drag **Clackski** to **Applications**, then open it.
2. Allow Clackski under **Privacy & Security → Input Monitoring** in macOS settings. Quit and reopen the app.
3. Open **Choose switch** and select a recording. Press **Tab** to hear a short typing preview, or switch to a text editor and try it yourself.

The download is signed by DigitxlLink LLC and notarized by Apple. To verify the file, run `shasum -a 256 ~/Downloads/Clackski.dmg` and compare the result with `SHA256SUMS` on the [release page](https://github.com/slyrhtml/clackski/releases/latest).

## At your keyboard

Click the keycap in the menu bar and choose **Open Clackski** to bring up the panel. The home view keeps your three most recent switches within reach. Open **Sound** to change the tone, lower the pitch or narrow the stereo spread. Under **Keys** you can turn down just the release sound. After 30 seconds without a keystroke, Clackski pauses the audio output until you type again.

| Home | Sound |
| --- | --- |
| [![Home panel with recent switches, sound toggle and volume slider.](docs/media/home.jpg)](docs/media/home.jpg) | [![Sound panel with Natural, Creamy, Thocky and Clacky tones above pitch, width and variation controls.](docs/media/sound.jpg)](docs/media/sound.jpg) |

| Shortcut | Action |
| --- | --- |
| ⌃⌥⌘K | Mute or unmute from any app |
| ⌘/ | Find a switch or setting in the panel |
| ↑ ↓ then Return | Highlight an item and select it |
| ← → | Adjust the selected slider |
| Tab | Hear the current switch |
| Esc | Leave search, go back or close the panel |

<details>
<summary>Browse all 23 built-in switches</summary>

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

</details>

## Permissions and updates

Input Monitoring lets Clackski read key-down and key-up events while you type in other apps. It uses the physical key position to choose a sample and place it in stereo. The listener is read-only. Clackski never records or transmits your typing.

The recordings ship with the app and work offline. Clackski checks GitHub for updates at startup and every ten minutes. A green arrow in the panel means a release is available. You choose when to install it. To disable those checks, turn off **App → Check for updates automatically**. If you’re coming from 0.1.0, download the installer once to get in-app updates.

<details>
<summary>The preview plays, but typing is silent</summary>

**Play a preview** works without Input Monitoring. Check that **Sounds** is on, enable Clackski in the macOS Input Monitoring list, then quit and reopen it. If the permission is already on, remove Clackski from the list and add it again.

</details>

## Custom sound packs

Create a folder such as `~/Library/Application Support/clackski/packs/myboard/` and add your recordings. A single `press/GENERIC.wav` is enough to get started.

```text
myboard/
  press/
    GENERIC.wav
    SPACE.wav        # optional
    ENTER.wav        # optional
    BACKSPACE.wav    # optional
  release/
    GENERIC.wav      # optional key-up sound
```

For a different sound on each keyboard row, use `GENERIC_R0` through `GENERIC_R4` in `press/`, starting at the number row. You can also add Space, Enter and Backspace recordings in `release/`. WAV, MP3, OGG and FLAC are supported. Reopen Clackski and look under **Choose switch → Your packs**.

## Command line

The executable inside the Mac app can preview a switch or change settings while Clackski is running.

```sh
alias clackski=/Applications/Clackski.app/Contents/MacOS/clackski

clackski list
clackski preview topre
clackski set switch oreo
clackski set tone creamy
clackski set volume 0.4
clackski get
```

Settings live in `~/Library/Application Support/clackski/config.toml`. To run from a terminal with its own Input Monitoring permission, quit the app and use `clackski run`.

## Build from source

On a Mac with Rust 1.92 or later and the Xcode Command Line Tools installed, run these from the repository root.

```sh
cargo test
./scripts/bundle.sh            # builds dist/Clackski.app
./scripts/bundle.sh --install  # also copies the app to /Applications
./scripts/dmg.sh               # builds dist/Clackski.dmg
```

The panel blur uses an undocumented macOS API and may change with macOS updates. For bug reports, switch requests and pull requests, see [Contributing](CONTRIBUTING.md).

## License and recordings

DigitxlLink LLC publishes the code under the [MIT license](LICENSE). The Clackski name and logo are excluded. Rust dependency notices are in [Third-party licenses](THIRD-PARTY-LICENSES.txt).

Hai Nguyen’s [Mechvibes](https://mechvibes.com) recordings are licensed under [CC BY 4.0](assets/sounds/LICENSE-mechvibes.txt). They were split by key, mixed to mono and faded at the end. The other switch recordings come from Thomas Lai’s [kbsim](https://github.com/tplai/kbsim) under its [MIT license](assets/sounds/LICENSE-kbsim.md). The comparison clip sequences the Mechvibes Cherry MX Red and kbsim Holy Panda and Kailh Box Navy recordings at matched peak levels. See the [sound credits](assets/sounds/CREDITS.txt) for the full pack breakdown.
