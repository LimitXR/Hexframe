# Code signing policy

Free code signing provided by [SignPath.io](https://signpath.io), certificate by [SignPath Foundation](https://signpath.org).

> Status: application pending. Until it is approved, releases are not signed.

## How releases are built

Every installer published in [Releases](../../releases) is built by GitHub Actions from the source code in this repository ([release workflow](.github/workflows/release.yml)). Nothing is built or signed on a personal computer.

## Team roles

| Role | Members |
| --- | --- |
| Committers and reviewers | [LimitXR](https://github.com/LimitXR) |
| Approvers | [LimitXR](https://github.com/LimitXR) |

All team members use multi-factor authentication on GitHub and SignPath. Each signed release is approved by hand.

## Privacy

Hexframe does not collect telemetry and does not send information about you to its authors.

It only connects to these services, to show what you ask for:

- **warframe.market**: items, orders and prices. If you sign in, also your orders and your trade status.
- **api.warframe.com** (official world state), **warframestat.us** and **browse.wf**: Void fissures, world cycles, Baro Ki'Teer and arbitrations.
- **raw.githubusercontent.com** (WFCD) and **wiki.warframe.com**: item images and mod cards.

Your warframe.market session is stored only in Windows Credential Manager on your PC. Hexframe never sees your password. It reads the list of running programs only to check whether Warframe is open, and it does not modify or inject into the game.

The installer includes an uninstaller (Windows Settings > Apps > Hexframe).
