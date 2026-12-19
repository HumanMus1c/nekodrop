# AI assistant · MCP

[v3.5.0 Stable](https://github.com/zheznanohana/nekodrop/releases/tag/v3.5.0)

[简体中文](MCP) · English

New installations include **AI assistant (MCP)** by default. Open the lightning bolt in nekodrop and copy the setup prompt into your AI client. Alternatively merge the JSON entry into its server list. For Codex, use the actual executable path from the page:

```toml
[mcp_servers.nekodrop]
command = 'C:\Program Files\nekodrop\nekodrop-mcp.exe'
args = ["--stdio"]
```

## Access

Access starts in read-only mode. Turning it off persists across restarts. Call `overview` to check the version, service and radio. **Allow changes** offers 30 minutes, 1 hour, this session or always. Always persists until revoked. Performance tuning requires a separate switch each session. Changes to access take effect immediately. Run setup again and uncheck the component to remove it.

## Troubleshooting

- Ask “Why can't my phone see my computer?” Use `diagnose` and `wiki_search`. Read the bundled Wiki offline through `nekodrop://wiki/slug`.
- `repair_discovery` requests a radio wake retry. Check discovery and perform a transfer. Use `set_speed_display` to toggle speed display and `undo` to restore its previous value.
- Use `history_query` to filter transfer history by date, direction and status. Use `log_query` for classified service and worker errors since MCP activation, filtered by source, category and an inclusive since_ms / until_ms range. Both accept limit and offset. MCP retains up to 8192 classified events from the last hour and clears them when disabled. The summary counts observations in the last ten minutes. Section 01 shows coverage, truncation and omitted groups. Section 10 shows the latest 32 groups by source, event, category, code and signal. First and last observations do not imply continuous failure. Use log_query for individual events.
- Retrieve a repository skill or agent using `workflow` or MCP Prompts: `fix-nekodrop`, `add-wifi-card`, `wifi-card-adapter`, `throughput`, `field-testing`, `report-regression`. In a checkout, clients with delegation support can hand off work to the adapter agent.

## Measuring transfers

Tell the assistant which devices you have. Use `test_begin` and `test_results` on the same connection. Test one device pair at a time.

- **peer:** start on both computers. Transfer one sample in each direction, compare stages and byte counts and verify both SHA-256 hashes.
- **phone:** send a sample to the computer and back. Ask the user to open and verify it on the other device. Keep user confirmation separate from the local trace.

## Tuning

Save `profile_export`. Measure three or more baseline runs. Hold direction, device, distance and file size constant. From `overview`, choose one supported option (highThroughput, coexPlan, stationWifi6, fastUnlock or dataPlaneAccel). When idle, call `trial_start` with that key, current boolean baseline and lost_windows. Wait for radioTrial and radio readiness, then repeat the measurements. Compare median speeds with `compare_runs`. Repeat incomplete windows. End with `trial_stop` or let the service restore normal settings after 120 seconds. A 120-second cooldown follows. During a trial, choose Save in the assistant page to keep it. Use `channel_trial` for automatic channel selection (0), 6, 44 or 149.

Use `buffer_status` with a running protocol (airdrop, localsend, quickshare, mta, xiaomi, xiaomi-lyra or huaweishare) for current values, units, defaults and limits. Lyra sendLanes (1–32) and receiveLanes (1–8) are counts. Pass a 1 KiB precision patch to `buffer_trial`, for example `{"protocol":"airdrop","values":{"fileRead":384}}`. Start a new transfer and check the socket readback. The assistant page exports, imports and restores tuning profiles. Import checks the nekotune/1 format, SHA-256, hardware ID, supported options and bounds.

Install adapter experiments from the store or open a local `.nekoexp` file. Matching switches appear under Card & advanced → Experimental. Toggle a feature, review the linked settings and save. [Package structure](Experiments).

## Troubleshooting and reports

Start with `diagnose`. Match the incident to the protocol, direction, time and stage. Explain what happened, a likely cause and one check. Stop if resolved. Otherwise show the copyable `prepare_feedback` report in chat first.

The Markdown report contains Windows build and driver fields, service and protocol states, interface counters, radio and buffer settings, event timestamps, errors, measurements and audit entries. Keep the initial assessment separate. The assistant asks “Can you file or add to a GitHub Issue?” and waits for an explicit answer.

If you answer no, copy the report to the nekodrop QQ group **1137780084**. With write access, `save_report` saves a `.md` file under `%LOCALAPPDATA%\nekodrop\reports`. Press Win+R, paste the returned `notepad.exe` command and press Enter. In Notepad press Ctrl+A and Ctrl+C. Paste into the group, or drag the file into chat. Send the steps separately.

## Issues and PRs

After an explicit yes, suggest an existing thread, a bug report, a new adapter request or a tested fix PR. Draft a comment or a title and filled-in template, and provide the link.

Use `audit` to review the last 32 write requests. Start with `prepare_feedback` and use `pr_reference` to match the merge SHA and format the original author mention. Load `report-regression` and use the client's GitHub connection or gh. Search existing issues, collect reproduction steps, identify the introducing commit and mention the original PR author on confirmed regressions. Review the body, evidence and mentions before posting.

The local bridge uses stdio and Windows named pipes. Diagnostics include card model, protocols, stages and counters. Local paths, filenames, SSIDs and credentials stay out of these results. Cloud clients may send results to their model provider.
