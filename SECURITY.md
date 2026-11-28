# Security policy

BidForge is a local demonstration, not a production procurement system. Its buyer/vendor role switch is not authentication or an access-control boundary. Do not use real bids, customer data, employer code, credentials, or confidential information.

The server binds to `127.0.0.1` by default so the demo is available only on the local machine. Do not change the bind address to expose it to a network; the application has no login, organization isolation, or production security review.

If you find a security issue, use GitHub's private vulnerability reporting for this repository when available. Otherwise, contact the owner through the [GitHub profile](https://github.com/SMKehTDOG2335) before sharing exploit details publicly. Do not include secrets or private data in an issue.
