<p align="center">
  <img src="docs/assets/cover.png" alt="Super-Notch: stop ignoring your notch" width="100%" />
</p>

<p align="center">
  <b>Stop ignoring your notch.</b><br>
  Super-Notch turns it into a live widget panel for music, weather, calendar, stats and more. Free, fast, native.
</p>

<p align="center">
  <a href="../../releases/latest"><img src="https://img.shields.io/github/v/release/01134K/Super-Notch?label=download&color=ffd21e" alt="Download"></a>
  <img src="https://img.shields.io/badge/macOS-13%2B-black?logo=apple" alt="macOS 13+">
  <img src="https://img.shields.io/badge/Apple%20Silicon%20%2B%20Intel-universal-555" alt="Universal">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-32d74b" alt="MIT"></a>
</p>

<p align="center">
  <b>English</b> · <a href="README.th.md">ภาษาไทย</a>
</p>

## Install in one line

Open **Terminal** and paste:

```bash
curl -fsSL https://raw.githubusercontent.com/01134K/Super-Notch/main/install.sh | bash
```

It downloads the latest release, puts **Super-Notch** in Applications and opens it, with no "could not verify" prompts. Run it again any time to update; your settings are kept.

<details>
<summary>Uninstall</summary>

```bash
curl -fsSL https://raw.githubusercontent.com/01134K/Super-Notch/main/install.sh | bash -s -- --uninstall
```

Add `--purge` at the end to delete your settings too.
</details>

## Why Super-Notch?

- 🎵 **Your music, one glance away.** Artwork, seek bar and controls for Music, Spotify and your browser.
- 🧩 **Widgets you arrange.** 14 widgets, pages of 3 or 4 slots, each widget 1–3 slots with a layout made for its size.
- ⚡️ **Live activities.** Volume, brightness, charging and AirPods pop out beside the camera, no more system HUD.
- 📂 **A shelf for files.** Drop files on the notch, drag them out later, or AirDrop them in one go.
- 🤖 **Made for developers.** See your Claude Code and Codex limits and when they reset, without typing `/usage`.
- 🔒 **Private by design.** No account, no tracking, no analytics. Your clipboard, files and AI logs never leave your Mac.
- 🪶 **Light and native.** Rust + Tauri, a few MB, works on every display (a drawn notch on screens without one).

## Features

- **Now Playing:** artwork, title, artist, a seek bar and play/pause/next/previous.
  - Works with Music, Spotify, browsers and any app that shows in Control Center.
  - While music plays, the artwork and a level meter sit beside the camera, tinted with the artwork's color.
  - Click the artwork to bring the app that is playing to the front.
  - Players that send no artwork (Firefox, for one): the song is looked up in Apple's iTunes catalogue, which sends its title and artist to Apple (can be turned off). Otherwise the app's icon is shown.
- **Live activities** beside the closed notch:
  - Volume and brightness keys show their level in the notch instead of the system HUD.
  - Charger plugged in or pulled out, low battery at 20% and 10%.
  - AirPods and other Bluetooth devices connecting or disconnecting, with their battery.
  - A running timer counts down beside the camera.
- **File shelf:** drag files up to the notch and drop them.
  - They wait there, even across restarts, until you drag them out into any app.
  - Share them all with AirDrop. Double-click opens a file and right-click shows it in Finder.
- **Calendar:** your next events today and tomorrow, in each calendar's color.
- **Tools:** a timer you set with a slider (1–120 minutes), plus CPU, GPU, memory and network use, as bars or (in a wider widget) graphs of the last minute.
- **AirDrop:** drop files on the AirDrop widget to send them straight away.
- **Apps & Links:** up to 12 apps and web links per widget, opened from the notch. A link is checked when added (the page must load), named after the site, and its icon is kept on the Mac, so the site is only contacted then.
- **Weather:** now, the next hours and the next days for your city (or the city of your time zone), from Open-Meteo. Only the city's name is sent.
- **Clipboard:** text you copied lately; click one to copy it again. Kept in memory only, and copies that password managers mark as private are skipped.
- **Mirror:** your camera, flipped like a mirror. It runs only while its page is on show.
- **Batteries:** the Mac and every connected Bluetooth device, with its battery, from macOS or straight from the device's Bluetooth Battery Service (most mice and keyboards have one).
- **Claude Code and Codex:** two widgets for programmers. Claude Code shows what `/usage` shows (the current session and the current week, per model where the plan has one) with when each resets, as Claude Code keeps them, plus today's and the week's tokens; Codex shows how much of its rate limits is used and when they reset, as Codex logs them. Read from the logs both keep on the Mac (token counts and times only, never what was said); nothing is sent anywhere, and nothing is read unless the widget is placed.
- **World clock:** the time in up to 4 cities, as a list or as clock faces.
- **Your own pages:** out of the box the notch has one page, Home (Now Playing and Calendar). Add pages in Settings: one widget alone (the tab takes its name, e.g. "Shelf") or a group you name yourself, which can start empty. Every tab can have an icon of your choice; swipe sideways with two fingers on the trackpad to go from page to page. Each page is 3 or 4 slots wide (a 4-slot page widens the notch while it shows) and each widget takes 1, 2 or 3 slots, with its own look and a layout made for each size (System Stats, for one, shows bars in 1 slot and graphs when wider). Weather, World Clock and Apps can be placed more than once, each with its own settings (say, the weather in two cities). A live preview shows each page as you arrange it.
- **Export and import** your settings and page layout as a `.json` file, for another Mac or after a reinstall.
- **Every display:** by default the notch follows the pointer to whichever display you use (or stays on the notch display or the main display).
  - Displays without a camera notch get a drawn one. Choose up to 3 things for it to show: clock, date, song, battery, CPU or memory. Or show it only when something new happens, or only when you point at the top of the screen.
- **Over full-screen apps:** the notch keeps out of the way of full-screen videos and apps, coming and going with the menu bar when you point at the top of the screen (or stays hidden there, if you prefer).
- **Settings:**
  - Open the notch by hovering or by clicking, and set the hover delay.
  - Choose how big the open notch is: small, normal, large or larger.
  - Turn each feature on or off.
  - A light trackpad tap when the notch opens.
- **English and Thai.**

## Other ways to install

### Download the .dmg instead

Prefer installing by hand?

Get the latest `.dmg` from [GitHub Releases](../../releases/latest). One file works on Apple Silicon and Intel Macs. The app is not notarized by Apple, so the first time macOS blocks both the `.dmg` and the app:

1. Open the `.dmg`. If macOS says it "could not verify" it, click **Done**, then go to **System Settings → Privacy & Security** and click **Open Anyway**.
2. Drag **Super-Notch** to **Applications** and open it.
3. macOS blocks the app once more: click **Open Anyway** in the same place.

Or skip the prompts by running this in Terminal before opening the `.dmg`:

```bash
xattr -d com.apple.quarantine ~/Downloads/Super-Notch_*.dmg
```

### Build from source

You need macOS 13 or later, the Xcode Command Line Tools, [Rust](https://rustup.rs) and the Tauri CLI:

```bash
cargo install tauri-cli --version "^2" --locked
rustup target add x86_64-apple-darwin aarch64-apple-darwin   # Now Playing helper for both kinds of Mac
```

```bash
scripts/setup-signing.sh   # once: a free local signing certificate
scripts/build.sh           # → target/release/bundle/macos/Super-Notch.app
scripts/build.sh dmg       # also → target/release/bundle/dmg/Super-Notch_<version>_<arch>.dmg
```

## Permissions

| Permission | Needed for | Asked |
|---|---|---|
| **Accessibility** | Showing the volume and brightness keys in the notch | From the menu bar icon or the settings window |
| **Calendar** | Your events on the Home tab | When you click "Show my calendar" |
| **Bluetooth** | AirPods and other devices connecting | The first time it checks |
| **Camera** | The Mirror widget | The first time you open its page |

Everything else (Now Playing, the shelf, battery, stats) needs no permission.

## How it works

- **Rust + Tauri v2.** A Cargo workspace:
  - `crates/core`: pure logic (layout, hover, live activities, timer), with unit tests.
  - `crates/platform-macos`: screens, keys, battery, Bluetooth, calendar and stats.
  - `crates/media-helper`: the Now Playing reader.
  - `src-tauri`: the app; `src-tauri/src/widgets` has what each widget shows (weather, clipboard, devices…).
  - `ui/`: plain HTML, CSS and JavaScript: `widgets/` (one folder per widget, each registered with `SuperNotch.widget()`; see [docs/WIDGETS.md](docs/WIDGETS.md) to add one), a folder per window (`notch/`, `settings/`), and `shared/` for the icons and translations. Settings previews draw the real widgets with sample data.
- **The notch window** is a transparent, non-activating panel above the menu bar, on every Space. It lets clicks through to the menu bar while the notch is closed. A loop samples the pointer to decide when to open; the shape itself animates in CSS.
- **Now Playing:** since macOS 15.4 only Apple-signed processes may read what is playing. `/usr/bin/perl` is one of them, so the app runs a small dependency-free Rust library inside it, which streams JSON back (the same trick as `mediaremote-adapter`). The library is compiled by `src-tauri/build.rs` and embedded in the app.
- **Volume and brightness keys:** an event tap takes over the keys, and the app changes the volume (CoreAudio) and the built-in display's brightness (DisplayServices) itself.

Super-Notch uses private Apple frameworks (MediaRemote, DisplayServices, MultitouchSupport), so it cannot be sold on the Mac App Store.

## License

[MIT](LICENSE)
