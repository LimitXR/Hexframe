# Hexframe

A Warframe companion app for Windows. It sits on top of the game and brings [warframe.market](https://warframe.market) trading, world rotations and your trade status together in one place, so you don't have to alt-tab to a browser.

Open it over the game with a shortcut, find an item, and copy a ready-made whisper to paste in the in-game chat. Or check the open world cycles, Baro Ki'Teer and today's arbitration while you play.

## Built with Rust, made to stay out of the way

Hexframe is written in Rust with [Tauri](https://tauri.app), so it stays light while the game runs:

- **Small:** the installer is about 4 MB. It uses the WebView2 runtime that already ships with Windows instead of bundling a whole browser, as Electron apps do.
- **Fast:** search, filtering and sorting run in native Rust code, with no garbage collector pausing it.
- **Light on resources:** the Rust core uses about 22 MB of RAM, and about 210 MB in total with the interface open (measured on Windows 11). CPU use stays around 1% with the window open, and it waits in the tray while you play.
- **Safe by design:** Rust's memory safety rules out whole classes of crashes, and the code that talks to warframe.market is covered by tests.

## Features

- **Overlay over the game** with `Alt+Shift+M` (you can change it). From the tray it opens as a normal window.
- **Search** in English or Spanish, with your recent items.
- **Item page**: sellers and buyers sorted by in game, online and offline, with price and status filters. One click copies the whisper.
- **Sets**: jump between a set and its parts, and see whether buying the parts is cheaper.
- **Selling**: sign in with your warframe.market account to post, edit and close your orders from the app.
- **Status**: shows you online while Hexframe is open and in game while Warframe is running. You can also pick a status and keep it for a set time.
- **Favorites** and a **cart** with the total in platinum and trading tax.
- **Rotations**: open world cycles, resets, Baro Ki'Teer, arbitration and Void fissures (normal or Steel Path).
- English or Spanish interface. Spanish uses the game's official item names.

## Install

1. Download the latest `Hexframe_..._x64-setup.exe` from [Releases](../../releases) and run it. While Windows is still getting to know the installer, SmartScreen may warn you: click "More info", then "Run anyway".
2. Set Warframe to **borderless window**. Windows can't draw over exclusive fullscreen.

## Privacy

Hexframe never touches the game: it only reads the list of running programs to see whether Warframe is open. You sign in on the official warframe.market page, so Hexframe never sees your password. Your session is stored in Windows Credential Manager on your PC. Every trade action is manual.

## Disclaimer

Hexframe is a free, non-commercial fan project. It is not affiliated with, endorsed by or sponsored by Digital Extremes Ltd. or warframe.market. Warframe and the Warframe logo are trademarks of Digital Extremes Ltd. All game names, images and data belong to their respective owners.

Hexframe does not modify, inject into or automate the game. It does not trade for you: every order, whisper and status change is something you do yourself. It uses the public warframe.market API within its rate limits. Use it at your own risk and follow the [Warframe Terms of Use](https://www.warframe.com/terms) and the warframe.market rules.

Hexframe was built with AI assistance: LimitXR designed and tested it, and most of the code was written with Claude (Anthropic). Review the code before relying on it.

This repository contains no game assets. Item images and mod cards are loaded at runtime from the sources below.

## Credits

| Source | Used for | License |
| --- | --- | --- |
| [warframe.market](https://warframe.market) API | Items, orders, prices, your account and status | Their terms of service |
| [WFCD warframe-items](https://github.com/WFCD/warframe-items) | Item images, mod stats, names | MIT (data and images © Digital Extremes) |
| Warframe official world state (api.warframe.com) | Void fissures | © Digital Extremes |
| [warframestat.us](https://warframestat.us) by WFCD | Open world cycles, Baro Ki'Teer | MIT |
| [browse.wf](https://browse.wf) | Arbitration schedule | Credited, used read-only |
| [WARFRAME Wiki](https://wiki.warframe.com) | Mod cards and part icons | Text CC BY-NC-SA 3.0, images © Digital Extremes |
| [Barlow](https://github.com/jpt/barlow) by Jeremy Tribby | Typeface | SIL Open Font License 1.1 |

Made by LimitXR, with Claude by Anthropic as co-author. Built with [Tauri](https://tauri.app), [Svelte](https://svelte.dev) and Rust.

## Build from source

Requires Rust, Node.js 20+ and the [Tauri prerequisites](https://tauri.app/start/prerequisites/) for Windows.

```
npm ci
npm run build
```

The installer is written to `target/release/bundle/nsis/`.

## Code signing

Free code signing provided by [SignPath.io](https://signpath.io), certificate by [SignPath Foundation](https://signpath.org) (application pending: current releases are not signed yet). See the [code signing policy](CODE_SIGNING_POLICY.md).

## License

Code: [MIT](LICENSE). The license covers Hexframe's own code only, not Warframe content or third-party data.
