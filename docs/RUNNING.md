# Run BidForge

## Current source branch

Install Rust 1.89 or newer, then from the repository root run:

```sh
cargo run
```

Open [http://127.0.0.1:3000](http://127.0.0.1:3000). Register a fictional buyer or vendor account with a password of at least 12 characters. Registration does not send email. To try the full workflow, use one buyer account to publish an RFQ and a separate vendor account to submit a bid. Return to the buyer account, close the request, view its evaluation, and award an offer. Prices remain sealed from the buyer until closing and private between vendors.

| Environment variable | Default | Purpose |
|---|---|---|
| `PORT` | `3000` | HTTP port |
| `BIDFORGE_HOST` | `127.0.0.1` | Bind address |
| `BIDFORGE_DB` | `data/bidforge.sqlite3` | SQLite database path |

Use only fictional procurement data. Local SQLite data persists at the configured path; there is no account recovery or verified identity.

## Existing Windows v0.1.0 release

The [published Windows x64 v0.1.0 archive](https://github.com/SMKehTDOG2335/bidforge/releases/download/v0.1.0/bidforge-windows-x86_64.zip) is the earlier seeded demo build and does not contain the account-based marketplace changes on `codex/multiplayer-mvp`. Extract the archive, run `bidforge.exe`, then visit `http://127.0.0.1:3000`. Do not confuse the old release with the current source branch.

## Marketplace Windows v0.2.0 release

Download the [v0.2.0 Windows x64 archive](https://github.com/SMKehTDOG2335/bidforge/releases/download/v0.2.0/bidforge-windows-x86_64.zip) from the marketplace release. Extract it, open PowerShell in the extracted folder, and follow the included `RUNNING.txt`. It runs the buyer/vendor application locally; this is not a public hosted multi-user URL. The [v0.2.0 Release](https://github.com/SMKehTDOG2335/bidforge/releases/tag/v0.2.0) also includes a SHA-256 checksum file.

The [release workflow](../.github/workflows/release.yml) builds the Windows ZIP, creates a SHA-256 sidecar, and publishes both to a GitHub Release when a version tag beginning with `v` is pushed. The v0.2.0 marketplace release was built from `codex/multiplayer-mvp`; `main` and the Render UAT service still run the earlier demo.

## Render free UAT

The root [render.yaml](../render.yaml) configures a free Singapore web service, health check, and generated shared HTTP Basic username/password. Apply it as a Render Blueprint, then find the generated values in the service environment settings. The browser asks for these shared UAT credentials before the app loads; they are separate from each buyer/vendor's BidForge account.

The service uses `/tmp/bidforge.sqlite3`. Render free web services sleep after inactivity, and their filesystem is ephemeral; records can reset on sleep, restart, or redeploy. There is no paid disk or paid service in the Blueprint. Keep UAT data disposable and fictional. The currently configured live service may still be running the `main` demo build until the marketplace branch is reviewed and deployed.

## Rebuild the Windows archive

Install Rust 1.89 or newer, then run from the repository root:

```powershell
cmd /c scripts\package-windows-release.cmd
```

The script builds the optimized executable, creates `dist/bidforge-windows-x86_64.zip`, prints its SHA-256 hash, and lists the archive contents. `dist/` is ignored by Git.
