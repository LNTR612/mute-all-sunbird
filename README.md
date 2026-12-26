# Mute All

A [Sunbird](https://github.com/sunbird-tools/sunbird) plugin for Discord Phoenix that mutes every server you are in with one press, and mutes new servers as you join them.

## Features

- **Mute All button:** sits under Home in the server list. One press mutes all your servers until you unmute them.
- **Mute new servers:** a setting that mutes each server you join from then on. It is on by default.
- **Light on requests:** all your servers are muted in one request instead of one for each server.

## Install

1. In Discord, open **Settings → Sunbird → Plugins**.
2. Press **+ URL** and paste this link:

   ```
   https://raw.githubusercontent.com/LNTR612/mute-all-sunbird/main/mute-all.js
   ```

The plugin starts right away. You can also download `mute-all.js` and pick it with **+ File**.

## Settings

| Setting | Default | What it does |
| --- | --- | --- |
| Mute new servers | On | Mutes every server you join while Discord is open on this computer |

## Good to know

- There is no confirmation and no undo. To hear a server again, unmute it from its right click menu.
- Mentions still reach you, as in any muted server.
- If you unmute a new server, the plugin leaves it alone.

## Permissions

| Permission | Why |
| --- | --- |
| `gateway` | To know when you join a server |
| `discord-read` | To get the list of your servers |
| `discord-write` | To mute them |

It only talks to Discord, and it collects nothing.

## Requirements

Discord Phoenix with Sunbird on Windows, Linux or macOS.

## License

GPL-3.0-or-later
