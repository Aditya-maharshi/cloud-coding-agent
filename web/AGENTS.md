# Web
- Types mirror `contracts/api.md`.
- Live logs use `fetch` streaming of SSE (so the Authorization header works). Reconnect with `Last-Event-ID`; dedupe by `seq`.
- Render logs and diffs as text. Never `dangerouslySetInnerHTML`.
- Pages: run list, new run, run detail (status, timeline, terminal output, diff, approval card, pause/resume/cancel).
