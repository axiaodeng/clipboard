# Dev Clipboard Design

**Date:** 2026-04-13

**Goal**

Build a Windows desktop clipboard panel for developers that stores manually created text snippets, opens globally with `Ctrl + D`, and lets users click a snippet to copy it immediately and close the panel.

**Scope**

- Windows only
- Installer must work without administrator permissions
- First version supports only plain text and code snippets
- The app manages only manually added snippets
- Data is stored under the install directory in a fixed `data` subfolder

**User Experience**

- The app runs as a tray utility after launch.
- Pressing `Ctrl + D` toggles a compact floating panel.
- The panel shows a `新增` action and a sorted snippet list.
- Clicking `新增` switches the top area into input mode.
- Pressing `Enter` saves the current text as a new snippet.
- Clicking a snippet copies its content to the system clipboard, increments its usage count, persists the update, and closes the panel.

**Non-Goals**

- No automatic clipboard history capture
- No support for images, files, or rich text
- No snippet edit, delete, search, or tags in the first version
- No cloud sync or cross-device data sharing

**Technical Approach**

Use `Tauri + Rust + React + TypeScript`.

- Rust handles global shortcut registration, tray behavior, window visibility, clipboard write access, and JSON file persistence.
- React renders the floating panel, add flow, and sorted snippet list.
- The app starts as a single-instance desktop utility.

**Window Model**

- Create one hidden panel window at startup.
- Keep the panel frameless and always on top.
- Toggle the panel from the global shortcut and tray menu.
- Close-to-hide behavior keeps the app resident in the tray.

**Data Model**

Persist snippets in `data/clips.json` under the selected install directory.

```json
[
  {
    "id": "uuid",
    "content": "npm run dev",
    "copyCount": 12,
    "createdAt": "2026-04-13T10:00:00.000Z",
    "updatedAt": "2026-04-13T10:05:00.000Z"
  }
]
```

Field rules:

- `id`: stable unique identifier
- `content`: full snippet text
- `copyCount`: incremented every time the user clicks the snippet
- `createdAt`: creation time
- `updatedAt`: last save or copy time

**Sorting**

- Default sort is `copyCount desc`
- Use `updatedAt desc` as a tiebreaker to keep recent items near the top

**Persistence Behavior**

- If `data/clips.json` does not exist, create it with an empty array.
- If `data` does not exist, create it on first write.
- If the JSON file is unreadable or malformed, keep a `.broken.<timestamp>.json` backup and reset the working file to an empty array.

**Error Handling**

- If the global shortcut cannot register, show a visible warning in the panel and tray menu hint text where possible.
- If file writes fail, show a lightweight error message in the panel and keep the app running.
- If clipboard write fails, do not increment `copyCount`.

**Packaging**

- Produce a Windows installer that does not require admin rights.
- Allow user-selected install path during installation.
- Keep runtime data in the installed app directory under `data`.

**Verification**

- Install as a standard user without elevation.
- Launch app and verify tray icon appears.
- Press `Ctrl + D` to open and close the panel.
- Add a new snippet with `Enter` and restart the app to verify persistence.
- Click a snippet and verify clipboard content and incremented count.
- Open the panel again and confirm sort order reflects updated usage counts.
