# BidForge 0.1.0

First public runnable release of BidForge.

## Included

- Windows x64 executable archive: `bidforge-windows-x86_64.zip`.
- Demo buyer/vendor views with server-side sealed-bid redaction.
- Transparent weighted evaluation, anomaly checks, critical award confirmation, and an audit trail.
- Fictional seed requests and vendors. No external model calls or API keys are required.

## Run

Extract the archive, run `bidforge.exe`, and open `http://127.0.0.1:3000`. Keep its console window open while using the demo. See [RUNNING.md](RUNNING.md) for details.

## Limitations

The role selector is not authentication. Use fictional data only and keep the server on loopback. RFQ creation and AI quote import are not included in this release.

The archive includes a third-party dependency license inventory in addition to the executable and run instructions.

SHA-256 for the Windows x64 archive: `9cdce04d693f39561875e0920df809e022116e558388bf64326c01f9bb98bce5`.
