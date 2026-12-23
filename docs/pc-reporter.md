# PC health reporter
[Docs](README.md) / PC health reporter

The Linux client reads CPU, memory, uptime, and root disk use. It sends one signed report and exits. Zed activity is optional. The client sends no editor data unless you set `ZED_PUBLIC_WORKSPACES`.

Set `SIGNING_KEY` on the server and client to the same random value of at least 32 bytes. The existing `SIGNING_KEY` in your `api/.env` can serve this purpose. Set `PC_ID` on both sides, or use the default `main`. The client takes `API_URL` as the server base URL. It defaults to `http://127.0.0.1:8080`. Use HTTPS for remote reports. Do not publish the signing key or send it in a request body.

From `api/client/`, build the client. Supply the same environment values as the server before you run one report:

```sh
cargo build --release
./target/release/pc-report-client
```

For periodic reports on the PC, install the binary at `~/.local/bin/pc-report-client`. Save `API_URL`, `PC_ID`, and `SIGNING_KEY` in `~/.config/upayan-pc.env` with mode 0600. Create these user units:

```ini
# ~/.config/systemd/user/upayan-pc.service
[Unit]
Description=Send PC health to upayan.dev
[Service]
Type=oneshot
EnvironmentFile=%h/.config/upayan-pc.env
ExecStart=%h/.local/bin/pc-report-client
```

```ini
# ~/.config/systemd/user/upayan-pc.timer
[Unit]
Description=Send PC health and Zed activity every 10 seconds
[Timer]
OnBootSec=10s
OnUnitActiveSec=10s
Unit=upayan-pc.service
[Install]
WantedBy=timers.target
```

After a change to the client, run `api/client/install.sh`. It builds with `--locked` and replaces `~/.local/bin/pc-report-client` in one step, so the timer never starts a half-written binary. Then run `systemctl --user daemon-reload`, then `systemctl --user enable --now upayan-pc.timer`. With `REDIS_URL`, reports and replay watermarks survive API restarts in the shared coordinator; standalone mode holds only the latest report in memory. `online` becomes false after 45 seconds without a report. Signatures cover the timestamp, PC ID, and exact JSON body. The server rejects stale or repeated timestamps across all replicas. Synchronize the PC clock. Do not expose port 8080 without a TLS proxy.

To publish Zed activity, set `ZED_PUBLIC_WORKSPACES` in the client environment. Give it an absolute directory. The directory covers itself and every workspace below it. Separate multiple directories with colons. For example, set `ZED_PUBLIC_WORKSPACES=/home/user/dev/personal` in `~/.config/upayan-pc.env`.

Choose only workspaces whose file names can appear on a public website. The client reads Zed's local SQLite database in read-only mode. It sends the workspace name, active file name, session seconds, and GitHub repository slug when available. It never sends full paths or file contents. It excludes hidden files. Keep the allowlist unset to keep file names private.

The database format is private to Zed and can change. The client reports the last selected allowlisted workspace while the Zed process runs, even when the screen is locked or Zed is in the background. A workspace timestamp does not measure keyboard activity. When Zed closes, the client retains the last session with `is_active: false`. It also retains that session when the latest workspace is remote or not allowed. Remote workspaces are never reported. A local allowed workspace with no saved file tab is reported with a generic label: "Reviewing changes" for a git diff, "Previewing markdown" for a markdown preview, and "Browsing project" otherwise. Terminal and agent panels are not tabs, so focus there keeps the last open file.

The timer measures the interval since its first observation of a session. A file or workspace change does not reset the interval. An observation gap over five minutes starts a new session. The client stores the observation in `~/.local/state/upayan-pc/zed.json` with restricted permissions.
