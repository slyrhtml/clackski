# Clackski

Mechanical keyboard sounds for every key you press on your Mac. Written in Rust.

## Run it

    ./scripts/bundle.sh
    open dist/Clackski.app

The first time, allow **Clackski** under System Settings > Privacy & Security >
Input Monitoring, then quit it from the keycap icon in the menu bar and open it again.

The build script signs with your Developer ID or Apple Development certificate
if you have one, so the permission survives rebuilds. Without one the signature
changes every build, and you may need to remove and re-add Clackski in that list.

## Installer

    ./scripts/dmg.sh

builds `dist/Clackski.dmg`, with the app and a shortcut to Applications. The app
is not notarized, so macOS on another Mac will block it until it is allowed
under System Settings > Privacy & Security.

The icon is made from `assets/logopng.png` by `swift scripts/make-icon.swift`.

## Settings

The window (menu bar icon > Open Clackski) works like a command palette: click the
magnifier or press ⌘ / to search, use ↑ ↓ and Return, ← → to adjust sliders, Tab to preview, Esc to go back
or close. Drag the top or bottom strip to move it.

Use the window, the command line, or edit
`~/Library/Application Support/clackski/config.toml`. A running app picks up
changes within a second.

    clackski list                 # switches
    clackski preview topre
    clackski set switch mxblue
    clackski set volume 0.4
    clackski set tone creamy      # natural, creamy, thocky or clacky
    clackski get                  # every setting and its current value
    clackski run                  # no window; uses the terminal's permission

The command is at `target/release/clackski`, or `cargo run --release -- <args>`.

Control+Option+Command+K turns sounds on and off from anywhere.

## Your own sound packs

Add a folder under `~/Library/Application Support/clackski/packs/`:

    packs/myboard/press/GENERIC.wav      required (or GENERIC_R0 … GENERIC_R4)
    packs/myboard/press/SPACE.wav        optional, also ENTER and BACKSPACE
    packs/myboard/release/GENERIC.wav    optional, also SPACE, ENTER, BACKSPACE

wav, mp3, ogg and flac work. Reopen the app to see a new pack in the list.

## Privacy

The keyboard listener is read-only. Keys are turned into sounds and discarded:
nothing is logged, saved or sent anywhere. macOS hides keystrokes in password
fields from it, so those are silent.

## Credits

- Switch recordings from [kbsim](https://github.com/tplai/kbsim) by Thomas Lai,
  MIT licensed (`assets/sounds/LICENSE-kbsim.md`).
- Keyboard sounds from [Mechvibes](https://mechvibes.com) by Hai Nguyen,
  licensed [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)
  (`assets/sounds/LICENSE-mechvibes.txt`). Modified: cut into one file per key,
  mixed to mono and faded at the end. These are the `mxblack-abs`,
  `mxblack-pbt`, `mxblue-abs`, `mxblue-pbt`, `mxbrown-abs`, `mxbrown-pbt`,
  `mxred`, `crystalpurple`, `oreo` and `toprepurple` folders.
