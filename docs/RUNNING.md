# Run the Windows release

The [latest Windows x64 release](https://github.com/SMKehTDOG2335/bidforge/releases/latest/download/bidforge-windows-x86_64.zip) contains the compiled application, this license, and a short `RUNNING.txt`.

1. Extract the ZIP to a folder you can write to.
2. Open PowerShell in that folder and run `.\bidforge.exe`.
3. Wait for the server address, then visit [http://127.0.0.1:3000](http://127.0.0.1:3000).
4. Press **Ctrl+C** in the PowerShell window to stop the server.

The app creates `data/bidforge.sqlite3` under its working directory and seeds fictional records when that database is empty. Keep the server on its default loopback address. This demo has no authentication and is not suitable for real or network-facing procurement.

## Rebuild the release archive

Install Rust 1.89 or newer, then from the repository root run:

```powershell
cmd /c scripts\package-windows-release.cmd
```

The script builds the optimized executable, creates `dist/bidforge-windows-x86_64.zip`, prints its SHA-256 hash, and lists the archive contents. `dist/` is ignored by Git.
