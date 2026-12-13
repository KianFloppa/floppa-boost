# Code signing policy

Floppa Boost is applying to the [SignPath Foundation](https://signpath.org) open-source program. Once approved, every official FloppaBoost.exe will be signed:

Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by [SignPath Foundation](https://signpath.org).

Until then, releases are unsigned; check a download with the SHA-256 on the [download page](https://floppaboost.pages.dev/download/#check) or the [GitHub release](https://github.com/KianFloppa/floppa-boost/releases).

## What gets signed

Only `FloppaBoost.exe`, built by the [Build and release](.github/workflows/build.yml) GitHub Actions workflow from this public repository, from the commit the release is tagged on. No other files and no third-party programs are signed. The exe's metadata always says product name "Floppa Boost", company "KianFloppa", and the same version as `Cargo.toml` and the release tag.

## Team roles

| Role | Who |
| --- | --- |
| Committers and reviewers | [KianFloppa](https://github.com/KianFloppa) (the repository's [collaborators](https://github.com/KianFloppa/floppa-boost/graphs/contributors)); changes from anyone else come as pull requests and are reviewed before merging |
| Approvers | [KianFloppa](https://github.com/KianFloppa): every release is approved by hand before it is signed |

Everyone with commit or signing rights uses multi-factor authentication on GitHub and SignPath.

## Privacy

The app contacts only floppaboost.pages.dev: it reads `/version.json` to check for updates and downloads an update from there. It sends no telemetry, no crash reports and nothing about your PC. Details: [privacy policy](https://floppaboost.pages.dev/privacy/).

## What the app changes, and how to undo it

Floppa Boost changes Windows settings only when you switch a boost on. Each boost explains what it changes and any trade-off before you use it, the old value is saved first, and switching it off (or "Revert everything") puts the old value back. Full list: [features page](https://floppaboost.pages.dev/features/).

Uninstall: open Floppa Boost, press **Revert everything**, close it, then delete `FloppaBoost.exe` and the folder `%APPDATA%\FloppaBoost`. Nothing else is installed.
