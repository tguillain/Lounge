<div align="center">

<img src="app/app-icon.png" width="120" alt="Lounge icon" />

# Lounge

**Your PC games, on the couch.**

A minimal, controller-first launcher that turns your Windows library into a console-style home screen, then gets out of the way the moment you hit Play. On a Mac, it does the same for the Switch games you've turned into Mac apps with nxnative.

![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?style=flat-square)
![macOS](https://img.shields.io/badge/macOS-Apple%20silicon-000000?style=flat-square&logo=apple&logoColor=white)
![Tauri](https://img.shields.io/badge/Tauri-2-24C8DB?style=flat-square&logo=tauri&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-core-000000?style=flat-square&logo=rust)
![Svelte](https://img.shields.io/badge/Svelte-5-FF3E00?style=flat-square&logo=svelte&logoColor=white)
![Installer](https://img.shields.io/badge/installer-~2.5%20MB-30d158?style=flat-square)
![License](https://img.shields.io/badge/license-MIT-8e8e93?style=flat-square)

**[⬇ Download for Windows or Mac](https://github.com/tguillain/lounge/releases/latest)**

</div>

<p align="center">
  <img src="docs/screenshots/home.jpg" alt="Lounge's Home screen: Call of Duty hero art with its logo, achievements and a Play button, friends online on the right, and a Recently played shelf below" width="100%" />
</p>

---

Steam's Big Picture mode is heavy. Store launchers are noisy. Lounge is neither: one calm screen with your games, your friends and a big **Play** button, designed for a DualSense in your hands and the PC across the room.

## Highlights

### 🎮 Built for the controller
- Full navigation with a **PS5 DualSense**, an Xbox pad, or keyboard and mouse. Switch any time.
- On-screen hints follow what you're holding: ✕ ○ △ for PlayStation, A B Y for Xbox, keys for the keyboard.
- Haptic tick on the controller you're using as you move between games, and soft, low navigation sounds you can turn off.
- The DualSense **light bar takes the colors of the selected game**, and player 1's battery level sits next to the clock, over USB or Bluetooth. A wireless Xbox controller shows its battery there too.
- The **Xbox button** works like the PS button: it opens the Quick Menu in game and the Control Center on Home. Turn off Game Bar's own use of that button in Windows (Settings shows you where), or both open.

### 👥 Several controllers, several players
- Connect as many controllers as you have players: **every DualSense** and Xbox pad moves around Lounge and opens the Quick Menu.
- Each one gets a **player number**, the lowest one free, as a console gives them. A DualSense shows it with its **white lights** under the touchpad, as a PS5 does: one in the middle for player 1, then two, three, four. Its light bar keeps the game's colors. In a game, the lights go back to the game.
- The **Players** screen, from a game's page or its options (△), shows each controller with its number, connection and battery. Press a button on one and its card lights up, so everyone finds theirs.
- For a Switch game, it also turns on **Press a button to join**: each player joins the game with a button press, in the order you choose, instead of the order macOS lists the controllers.
- On the Mac, the **Home button** of other controllers (Xbox, Switch Pro, 8BitDo…) opens the Quick Menu too.

### 🏠 A home screen worth landing on
- Full-bleed hero art and the game's official logo, straight from Steam's local cache.
- A *Recently played* shelf sized to your screen, with whole cards centered and the neighbours peeking out evenly.
- **Steam and PlayStation friends** online right now, with what they're playing (and on which console) and a one-press **Join** for Steam games.
- **Pin** your closest friends with △: they stay at the top of the list, even when they're offline.
- Steam installs and updates show their progress live on the game's card.

### 📚 A real library
- Every installed game as a grid of covers.
- Filter by store (Steam, Epic Games) and **sort by play time**, recently played, name or size.
- The line under each cover follows the sort: *145 h played*, *2 days ago*, *52 GB*.
- **Search** with an on-screen keyboard: it ignores accents and punctuation and understands initials, so *cs2* finds Counter-Strike 2.
- Hide the clutter (tools, demos, benchmarks) from Home without losing it.
- The Steam games you own but haven't installed have their own **Not installed** filter, with your play time on each. Their page has an **Install** button: Lounge shows your Steam libraries and their free space, then puts Steam's install window in front of it, even in full screen, and comes back to the game's page with the download progress once it starts. This uses your Steam Web API key.

### 🗂️ A page for every game
- Press **down** on Home, or **✕** on a game in the Library, to open its page: the art, the logo, its genres and a short description from the Steam store, the developer and the release date.
- Your play time, when you last played, the friends playing it right now, and how much space it takes and where.
- **Play**, your achievements, the game's folder and more options, one button each.
- Your Steam screenshots of the game, or the store's when you haven't taken any, full screen with ✕.

<p align="center">
  <img src="docs/screenshots/game-page.jpg" alt="Lounge's game page for Call of Duty: its logo over the hero art, genre, description and studio, Play, achievements, Game folder and More buttons, cards for play time with a 12-week chart, last played, friends playing and storage, and a strip of store screenshots" width="100%" />
</p>

### 📊 Stats
- A **Stats** tab next to Home and Library: your play time this week, day by day and against last week, and your streak of days played.
- Your most played games, over the last two weeks or all time, and your last 12 weeks at a glance. ✕ on a game opens its page.
- Each game's page shows its play time over the last two weeks, a 12-week chart, and your last and longest session.
- Steam only keeps totals on your PC, so the day-by-day history starts the day Lounge starts counting. Totals and the last two weeks come from Steam straight away.

<p align="center">
  <img src="docs/screenshots/stats.jpg" alt="Lounge's Stats tab: 7 h 07 played this week with a bar per day and a 3-day streak, the most played games of the last two weeks, and the last 12 weeks" width="100%" />
</p>

### 🏆 Steam achievements
- The Home screen shows how many achievements of the selected game you've unlocked.
- The game's Options menu opens the full list: latest unlocks first, then locked ones from most to least common, with unlock dates, the share of players who have each one, and rare ones in gold.
- Hidden achievements stay masked until you choose to reveal them.

<p align="center">
  <img src="docs/screenshots/library.jpg" alt="Lounge's Library on the Not installed filter: a grid of Steam game covers sorted by play time, each with a Not installed badge, next to the store and Hidden filters" width="100%" />
</p>

### ⏯️ A Quick Menu in game
- Press the **PS button** mid-game and a floating panel slides in over the game: *Back to Lounge* and *Quit game*, sound on or off, the sound output, a volume slider, and *Sleep*, *Restart* and *Shut down*. ○ takes you straight back to the game.
- It shows how long you've been playing, this session and in total, and your achievement progress: what you unlocked this session, or the most common ones still locked.
- The gear opens Lounge's Settings.
- No controller in hand? Pick a **keyboard shortcut** in Settings, like F10 or Ctrl + Shift + Q. Lounge only claims it while a game is running.
- Lounge tracks the session on its own, for Steam and Epic games alike: it knows when a game starts, brings it back to the front, and returns to Home when you quit.

### 🔌 Control Center
- Press the **PS button** on Home, or click the power icon, to switch the **sound output** (TV, speakers, headset, the controller's jack), put the PC to **sleep**, **restart** it, **shut it down** or quit Lounge.
- Restarting, shutting down and quitting ask first. Switching the output plays a soft chime on the new one.

### 🍎 Your Switch games on the Mac
For the Switch games you dumped from your own console and turned into Mac apps with [nxnative](https://github.com/seedds/nxnative) (or NX2Apple), on an Apple silicon Mac:
- Converted games in `~/Games/Switch` sit in your library with their name and icon, and play like any other: play time, stats, the Quick Menu.
- Your dumps in `~/Games/Switch/Dumps` (one folder per game with its NSP, XCI, NSZ or XCZ files, a Switch 2 dump, or a NUP file) wait under **To convert**. **Convert** turns one into a Mac app with nxnative, its progress on the game's card; **Stop converting** is in the game's options. The first build of a game takes 30 to 60 minutes.
- Games start **straight away**, without nxnative's settings window. Their own settings are on their page instead (**Settings**: console mode, language, full screen, rumble…), drawn from what each game offers and saved where nxnative keeps them, so they apply wherever you start the game from.
- The **Quick Menu opens over a game in full screen**, and the game takes the controller back as soon as you close it.
- **Settings → Switch** chooses the two folders, your console's `prod.keys` (Switch 2 dumps don't need them) and nxnative's folder (found on its own in `~/nxnative` or `~/NX2Apple`).
- macOS's **Games** app also answers the PS button: turn that off in **System Settings → Game Controllers**, or both open.
- On the Mac, Lounge is for these games for now: Steam and Epic libraries, friends, the sound output and the power options are Windows only.

<p align="center">
  <img src="docs/screenshots/mac-home.jpg" alt="Lounge's Home screen on a Mac: Mario Kart 8 Deluxe with a Switch badge, its play time and size, a Play button, and the game in the Recently played shelf" width="100%" />
</p>

### 🪶 Light on purpose
- The main window is **destroyed** while you play, not just hidden. What's left is a tray icon and a tiny watcher.
- Native Rust core on the system WebView2. No bundled Chromium, a ~2.5 MB installer.
- Every background effect is a static gradient. No animated wallpapers eating your GPU.

### ⚙️ Feels like a console
- **Start with Windows** and **open in full screen**, both opt-in from Settings.
- Press Options (≡), Tab, or the gear icon to open Settings.
- Lounge **updates itself**: a green dot on the gear icon means a new version is ready.

## Controls

| | DualSense | Xbox | Keyboard and mouse |
|---|---|---|---|
| Move | D-pad / left stick | D-pad / left stick | Arrow keys |
| Play / select | ✕ | A | Enter / click |
| Open a game's page | ↓ on Home, ✕ in the Library | ↓ on Home, A in the Library | ↓ on Home, Enter in the Library |
| Back | ○ | B | Esc |
| Game options and achievements | △ | Y | Right-click |
| Pin or unpin a friend | △ on a friend | Y on a friend | Right-click on a friend |
| Search the library | □ | X | / or Ctrl+F |
| Home ⇄ Library ⇄ Stats | L1 / R1 | LB / RB | Q / E |
| Settings | Options | Menu | Tab |
| Control Center (on Home) | PS | Xbox button | Power icon |
| Quick Menu (in game) | PS | Xbox button (Home on other controllers, on the Mac) | Your shortcut, set in Settings |
| Find your controller | Any button, with Players open | Any button, with Players open | |
| Full screen | | | F11 |

## Stores

| Store | Library | Artwork | Play time | Launch | Session tracking |
|---|---|---|---|---|---|
| Steam | ✅ | ✅ local cache, CDN fallback | ✅ | ✅ | ✅ |
| Epic Games | ✅ | ✅ launcher catalog | ✅ counted by Lounge | ✅ | ✅ |
| Switch, made with nxnative (Mac) | ✅ converted apps, and dumps to convert | ✅ the game's icon | ✅ counted by Lounge | ✅ | ✅ |
| Rockstar Games | 🔜 | | | | |

Lounge reads what your launchers already keep on disk: Steam library folders, app manifests, the artwork cache and your local play time, and the Epic Games Launcher's install records (old and new format) and catalog. No sign-in, no scraping.

Epic doesn't keep play time on your PC, so Lounge counts it itself: every Epic session it sees adds up, from the first one on. The same goes for Switch games on the Mac, whose apps Lounge reads from your games folder (their name, icon and title ID, in each app's `Info.plist`).

## Privacy

- Everything about your library is read **locally**, and the sessions Lounge counts for your stats stay in its own folder on your PC.
- A game's page asks the Steam store for its public description, genres and screenshots, without a key or your account, and keeps the answer on disk for a week.
- Steam friends, the full achievement lists and the games you haven't installed are optional. They need a free Steam Web API key, which Lounge stores in **Windows Credential Manager**, never in a file or in this repo. Without it, achievements fall back to what Steam keeps on your PC.
- PlayStation friends are optional too. You paste a sign-in token from Sony's own page once; Lounge swaps it for a sign-in that lasts about two months, keeps that in Windows Credential Manager, and only reads your friends list and their status. Sony doesn't offer a public API for this, so Lounge uses the one the PlayStation App uses, which Sony may change at any time.
- Lounge only opens `steam://` and `com.epicgames.launcher://` launch links, and on the Mac the Switch apps in your games folder. Anything else is refused.
- Converting a Switch game happens entirely on your Mac: Lounge runs nxnative there, and your dumps and `prod.keys` never leave it.

## Install

### Windows

1. Download `Lounge_x.y.z_x64-setup.exe` from the [latest release](https://github.com/tguillain/lounge/releases/latest).
2. Run it. It installs for your user account only, no admin rights needed.
3. Open Lounge from the Start menu, then turn on **Start with Windows** in Settings if you want the full console feel.

From 0.1.3 on, Lounge keeps itself up to date: a green dot on the Settings icon means a new version is ready, and **Settings → About** installs it in a few seconds. Updates are signed, and Lounge refuses any installer that isn't.

> The installer isn't code-signed, so Windows SmartScreen may warn about an unknown publisher. Choose **More info → Run anyway**.

### Mac

1. Download `Lounge_x.y.z_aarch64.dmg` from the [latest release](https://github.com/tguillain/lounge/releases/latest). It needs a Mac with Apple silicon.
2. Open it and drag Lounge to **Applications**.
3. Lounge isn't notarized by Apple yet, so the first time macOS says it can't check it. Open **System Settings → Privacy & Security**, scroll down to Lounge and choose **Open Anyway**. Versions before 0.2.4 were reported as damaged instead: update to this one.

It updates itself like on Windows. To convert games, install [nxnative](https://github.com/seedds/nxnative) and what its README asks for (Xcode, a few Homebrew tools and Python packages), and put your console's keys in `~/.switch/prod.keys`. Games you've already converted only need Lounge.

## Build from source

**You'll need** Windows 10 or 11 or an Apple silicon Mac, [Node.js](https://nodejs.org/) 20+, the [Rust toolchain](https://rustup.rs/), and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) (on Windows the Microsoft C++ Build Tools and WebView2, which Windows 11 already has; on a Mac, Xcode or its command line tools).

```bash
cd app
npm install
```

Run it in development, with hot reload:

```bash
npm run tauri dev
```

Build the release app and its installer (or the Mac app and its disk image), in `app/src-tauri/target/release/bundle/`:

```bash
npm run tauri build
```

Releases are built by GitHub Actions: pushing a tag such as `v0.2.1` (matching the version in `tauri.conf.json`) builds Windows and the Mac, signs their updates with the key kept in the repository's secrets, and makes a draft release with the `latest.json` that installed copies read to find updates. Running the workflow by hand only checks that both builds work.

To build one by hand, `npm run release` builds this computer's platform, signs it with the update key (kept outside the repo, in `~/.tauri/lounge.key`) and adds it to the release's `latest.json`.

Run the tests:

```bash
npm test
```

```bash
cd src-tauri && cargo test
```

## How it's built

```
app/
├─ src/                    SvelteKit front end (Svelte 5, TypeScript)
│  ├─ routes/+page.svelte    Home and Library
│  ├─ routes/quick-menu/     The in-game overlay
│  └─ lib/                   Components, gamepad input, library logic
└─ src-tauri/src/          Rust core
   ├─ steam.rs, epic.rs      Store detection (with a small VDF parser)
   ├─ switch.rs              Switch games made with nxnative, and the dumps left to convert (Mac)
   ├─ convert.rs             Runs nxnative's build of a dump and follows its progress
   ├─ nx_settings.rs         A Switch game's own settings and the choices saved for it
   ├─ watcher.rs, session.rs Game sessions: start, focus, quit
   ├─ playtime.rs            Play time Lounge counts itself, for Epic and Switch games
   ├─ history.rs             Every session, dated, for the Stats tab
   ├─ process.rs             Running games, even ones started as administrator, on Windows and macOS
   ├─ controllers.rs         Every connected controller and its player number
   ├─ pad.rs, quick_menu.rs  Every DualSense over HID, and the PS button overlay, over full-screen games on the Mac
   ├─ xbox.rs                Xbox controllers through XInput: Xbox button, Quick Menu, battery
   ├─ game_controllers.rs    On the Mac, other controllers through GameController: Home button, Quick Menu, battery
   ├─ shortcut.rs            The Quick Menu keyboard shortcut, held only in game
   ├─ dualsense_output.rs    Rumble, light bar and player lights reports for the DualSense
   ├─ lightbar.rs            The light bar color of each game
   ├─ friends.rs             Steam friends via the Web API
   ├─ owned.rs               The Steam games you own but haven't installed
   ├─ steam_install.rs       Steam libraries, and Steam's install window brought in front
   ├─ psn.rs                 PlayStation friends via the PlayStation App's API
   ├─ achievements.rs        Steam achievements, from the Web API or Steam's cache
   ├─ details.rs             A game's store page, screenshots and install folder
   ├─ audio.rs, power.rs     Sound output, volume and mute; sleep, restart, shut down
   ├─ update.rs              Signed self-updates
   └─ window.rs, autostart.rs Window lifecycle and Start with Windows
```

- **Rust** does the heavy lifting: scanning stores, trimming and caching logos, reading every DualSense over HID, tracking the running game, and managing the window.
- **Svelte** draws the interface and reads controllers through the Gamepad API while Lounge is on screen. DualSenses are the exception: Rust reads each one over HID, because over Bluetooth Windows stops seeing one once it sends the full reports that carry its battery level.
- They talk through a small set of Tauri commands and events.

## Roadmap

- [x] Session tracking, *Now playing*, artwork and play time for Epic games
- [ ] Rockstar Games Launcher support
- [x] Single instance: reopening Lounge brings back the running one
- [x] Subtle navigation sounds
- [x] Steam achievements
- [x] Control Center: sleep, restart, shut down and sound output
- [x] Session time and achievements of the running game in the Quick Menu
- [x] A keyboard shortcut for the Quick Menu
- [x] A page for every game, with its screenshots
- [x] PlayStation friends, and pinned friends
- [x] Stats: play time per day and week, streaks, most played games
- [x] Steam games you own but haven't installed, with an Install button
- [x] The Xbox button, the Quick Menu and the battery with an Xbox controller
- [ ] GOG, EA, Ubisoft and Battle.net libraries, and adding any game by hand
- [x] Lounge on the Mac, with Switch games made with nxnative: convert, play, their settings
- [ ] Steam and Epic libraries on the Mac
- [x] Several controllers: every DualSense, player numbers on their lights, the Players screen
- [ ] Phones as controllers, through a QR code on the Players screen

## License

Lounge is released under the [MIT License](LICENSE).

Game names, logos and artwork shown in Lounge and in these screenshots belong to their respective owners. Lounge only displays what your own launchers have already downloaded.

---

<div align="center">
<sub>Made for playing PC games from the couch. Built with Tauri, Rust and Svelte.</sub>
</div>
