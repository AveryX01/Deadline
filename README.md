# Deadline

A reminder that your time is running out, whether that's your life or just this quarter.

![Scrolling through the stats in Deadline](docs/MainGUI.gif)

See your whole life in numbers, or keep a constant reminder floating over everything else:

![Customizing the overlay, then dragging it around the desktop](docs/OnScreenOverlay.gif)

## Why

Procrastination makes it feel like anything can be pushed to tomorrow. This app reminds you of the one deadline you can't push back.

A whole life is hard to act on though, so it can also count down the current year or quarter, with your own notes beside the clock. Goals written on paper in January end up in a drawer and get forgotten. It's the idea behind David Goggins' accountability mirror: put them somewhere you can't avoid looking.

## Features

- **Life, Year or Quarter:** switch what it counts down at the top of the side panel. It starts on Quarter.
- **Year and Quarter:** how much is gone, how much is left, and how many of those hours are sleep, work, chores and free time.
- **Notes on the overlay:** in Year and Quarter, jot down a few next steps under **Customize overlay**. The overlay shows one at a time, switching every 10 minutes or however often you like. Click a note's circle to tick it off, and again within 3 seconds to undo.
- **Countdown to 80:** the years, days and seconds until your 80th birthday, and how much of that you'll actually be awake for.
- **Where the time goes:** years spent and still ahead for sleep, work and school, chores, and free time, plus your heartbeats so far.
- **Every month as a square:** the ones you've used, and the ones you have left.
- **You and everyone else:** how many people are younger or older than you, the odds of reaching each age, and births and deaths since you opened the app.
- **Overlay:** a small always-on-top counter you can drag anywhere. It takes the main window's place, and its **×** brings the window back. Minimizing the app opens it too.
- **Customizable overlay:** drag readouts in, out, or into a different order. Pick from seconds, minutes, hours, heartbeats, days, weekends, birthdays, waking hours and free hours (no heartbeats or birthdays in Year and Quarter).
- **Lives in the tray:** click the hourglass to open the app, or right-click it for the overlay and Quit. Only one copy runs at a time, so opening it again just brings back the one you have.
- **Sources included:** the **?** in the corner links to where the numbers come from.
- **Live data (optional):** asks once if it may fetch the newest figures from the WHO and World Bank. Otherwise it stays offline and uses the built-in ones. See [Privacy](#privacy).
- **Update notice:** with Live data on, it also asks GitHub for the newest release and shows a link if there's a newer one. It never downloads or installs anything itself.

The numbers are averages, not a prediction about you. They're mostly Canadian, with some US and world figures.

## Privacy

**Deadline never sends your data anywhere.** Everything is calculated on your own computer, and it works fully offline. There are no accounts, analytics or ads, and your birthday and notes are only saved in `Deadline.txt` next to the exe.

**So why does it ask to go online?** Figures like the world's population, birth and death rates, and the odds of reaching each age get updated over time. The app comes with a built-in copy, but if you turn on **Live data**, it downloads the newest ones from the World Health Organization and the World Bank each time you open it. It also asks GitHub whether there's a newer version of the app.

- It's off until you say yes, and you can switch it any time from the side panel.
- It only downloads public statistics and the newest version number. The requests are the same for everyone and contain nothing about you, though like any website, those three can see your IP address.
- If you say no, the app makes no connections at all. The links under the **?** and on the version number open in your browser, and only when you click them.

It uses roughly 120 to 150 MB of memory, and next to no CPU while it's sitting there.

## Requirements

Windows 10/11. It was made and tested on Windows 11.

## Build from source

Install the [Rust toolchain](https://rustup.rs), then:

```
cargo run --release          # build and run
cargo build --release        # just build: target\release\Deadline.exe
```

The release exe is standalone, and has no console window.

### Settings

Everything is saved in `Deadline.txt` next to the exe:

```
date_of_birth = 2000-01-31
live_data = no
mode = quarter
overlay = heartbeats, hours, seconds
period_overlay = free hours
note = Book the licence test
note = Gym after work on Monday
note_seconds = 600
```

`overlay` is for Life and `period_overlay` for Year and Quarter. Each note gets its own `note` line. The file holds your birthday and notes, so leave it out if you share the exe with someone.

## Architecture (for contributors and AI agents)

The main window and the overlay are the same exe. `Deadline.exe --overlay` opens the overlay, and each one starts the other and then closes, so it feels like a single app. They share settings through `Deadline.txt`.

| File | Role |
|---|---|
| `src/main.rs` | Entry point: opens the main window or the overlay. |
| `src/app.rs` | Main window state, and which screen is showing. |
| `src/handoff.rs` | Swapping between the main window and the overlay, including remembering the window's position and section. |
| `src/single.rs` | Keeps it to one copy: a second launch tells the running one to show itself. |
| `src/tray.rs` | The tray icon and its menu. |
| `src/update.rs` | Update check: reads which tag GitHub's `releases/latest` redirects to and compares it to the `Cargo.toml` version. |
| `src/curl.rs` | Runs Windows' own `curl.exe` for every web request. |
| `src/life.rs` | All the life estimates (time left, heartbeats, sleep, work, free time) from a date of birth. |
| `src/period.rs` | The Life, Year and Quarter modes, and when the current year or quarter starts and ends. |
| `src/sources.rs` | The text and links behind the **?**. |
| `src/settings.rs` | Reads and writes `Deadline.txt`. |
| `src/data/` | World and Canadian population, survival, birth and death figures: built in, or refreshed by `live.rs`. |
| `src/ui/` | Everything in the main window. `theme.rs` has the colors and fonts, `page.rs` and `wheel.rs` the snapping scroll, `customize.rs` the overlay editor. |
| `src/ui/sections/` | One file per section of the main page, listed in `SECTIONS` in `mod.rs`. Year and Quarter only have `period.rs`. |
| `src/overlay/pill.rs` | The overlay's contents, and dragging it. |
| `src/overlay/face.rs` | How the overlay looks. Shared with the preview in the editor, so the two always match. |
| `src/overlay/readout.rs`, `icons.rs` | The things the overlay can count down, and their icons. |
| `src/overlay/notes.rs` | Which note is showing. |
| `src/overlay/spring.rs` | The springy lag while dragging. |
| `src/overlay/window.rs` | The Windows calls the overlay needs. |
| `src/icon.rs`, `build.rs` | The hourglass icon, drawn in code and baked into the exe. |

**This is an accountability mirror, not a note app.** Its only job is to keep a few things in front of you. Note apps and planners fail here because you have to open them, and because writing in them already feels like progress. So before adding a feature, ask whether it helps someone *see* their next step or just gives them more to manage. On purpose, there is:

- **No history.** Ticking a note off deletes it. No dates, streaks, stats or "done" list.
- **No structure.** No categories, priorities, due dates or reminders. A note is one line of text.
- **Only five notes in rotation, one on screen at a time.** Any others wait their turn. A wall of text stops being read.
- **A slow rotation by default.** Constant movement gets tuned out like anything else.

Non-obvious decisions worth knowing before changing things:

- **The lifespan is fixed at 80** (`LIFESPAN_YEARS`), a round number between the US and Canadian averages.
- **`life.rs` and `sources.rs` go together.** If a number changes, update its source too.
- **Notes take turns by the clock**, not from when the overlay opened, so reopening it doesn't always start at the first one.
- **Adding an overlay readout:** list it in `ALL` in `readout.rs`, and in `choices` if it makes sense for a year or quarter, fill in the matches there, and draw it in `icons.rs`.
- **Going online is always behind `live_data`.** That includes the update check, so "Stay offline" means no connections at all.
- **Releases need a tag like `v1.0`** that matches the version in `Cargo.toml`. Raise that before tagging a new one, or the app will keep saying there's an update.
- **Web requests use the `curl.exe` that ships with Windows**, so there's no HTTP library. Anything that fails or looks wrong keeps its built-in figure.
- **The overlay reapplies its window style every frame**, because the window library and Windows both reset parts of it. Without that it gets white corners and steals focus.
- **The spring is solved exactly** rather than in small steps, so dragging feels the same at any frame rate. `CATCH_UP_SECS` sets how fast it follows and `OVERSHOOT` how bouncy it is.

## License

[GPL-3.0](LICENSE)
