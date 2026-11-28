# Run the Windows release

The [latest Windows x64 release](https://github.com/SMKehTDOG2335/bidforge/releases/latest/download/bidforge-windows-x86_64.zip) contains the compiled application, this license, and a short `RUNNING.txt`.

1. Extract the ZIP to a folder you can write to.
2. Open PowerShell in that folder and run `.\bidforge.exe`.
3. Wait for the server address, then visit [http://127.0.0.1:3000](http://127.0.0.1:3000).
4. Press **Ctrl+C** in the PowerShell window to stop the server.

The app creates `data/bidforge.sqlite3` under its working directory and seeds fictional records when that database is empty. Keep the server on its default loopback address. Without UAT mode this demo has no authentication and is not suitable for real procurement.

## Render UAT deployment

The root [render.yaml](../render.yaml) defines a free Singapore web service, health check, and generated HTTP Basic credentials. Connect this repository to Render as a Blueprint and apply the blueprint. Render will generate the UAT username and password; retrieve them from the service environment settings and share them only with UAT participants. The browser will prompt for those credentials. The service still uses fictional seed data and its buyer/vendor role switch is a demo control: this gate is for a limited UAT, not production identity or tenant isolation. Do not enter customer or confidential procurement data.

This free setup stores SQLite under `/tmp`, so its data can reset when the service sleeps, restarts, or redeploys. Render's free web services spin down after inactivity and use an ephemeral filesystem. Keep UAT records disposable. There is no paid disk or always-on service in this Blueprint.

## Rebuild the release archive

Install Rust 1.89 or newer, then from the repository root run:

```powershell
cmd /c scripts\package-windows-release.cmd
```

The script builds the optimized executable, creates `dist/bidforge-windows-x86_64.zip`, prints its SHA-256 hash, and lists the archive contents. `dist/` is ignored by Git.
