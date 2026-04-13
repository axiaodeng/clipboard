# Dev Clipboard Implementation Plan

> **For agentic workers:** REQUIRED: Use superpowers:subagent-driven-development (if subagents available) or superpowers:executing-plans to implement this plan. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a Windows-only Tauri desktop utility that opens a small clipboard panel with `Ctrl + D`, stores manually added text snippets on disk, and copies a clicked snippet while incrementing its usage count.

**Architecture:** The app is a single-instance Tauri process with one hidden panel window and a tray icon. Rust owns native behavior such as global shortcuts, clipboard writes, and JSON persistence. React renders the panel UI and calls Tauri commands for all state-changing actions.

**Tech Stack:** Tauri 2, Rust, React, TypeScript, Vite, Windows installer packaging

---

## File Structure

- Create: `package.json`
- Create: `vite.config.ts`
- Create: `tsconfig.json`
- Create: `index.html`
- Create: `src/main.tsx`
- Create: `src/App.tsx`
- Create: `src/styles.css`
- Create: `src/types.ts`
- Create: `src/lib/tauri.ts`
- Create: `src-tauri/Cargo.toml`
- Create: `src-tauri/tauri.conf.json`
- Create: `src-tauri/build.rs`
- Create: `src-tauri/src/main.rs`
- Create: `src-tauri/src/commands.rs`
- Create: `src-tauri/src/store.rs`
- Create: `src-tauri/src/window.rs`
- Create: `README.md`

## Chunk 1: Project Scaffold

### Task 1: Create the Tauri app skeleton

**Files:**
- Create: `package.json`
- Create: `vite.config.ts`
- Create: `tsconfig.json`
- Create: `index.html`
- Create: `src/main.tsx`
- Create: `src/App.tsx`
- Create: `src/styles.css`
- Create: `src/types.ts`
- Create: `src/lib/tauri.ts`
- Create: `src-tauri/Cargo.toml`
- Create: `src-tauri/tauri.conf.json`
- Create: `src-tauri/build.rs`
- Create: `src-tauri/src/main.rs`

- [ ] **Step 1: Scaffold the Vite React TypeScript frontend**

Run: `npm create vite@latest . -- --template react-ts`
Expected: project files created under `E:\code\dev-clipboard`

- [ ] **Step 2: Add Tauri dependencies and config files**

Run: `npm install`
Expected: frontend dependencies installed and `node_modules` created

- [ ] **Step 3: Initialize Tauri 2 for a desktop app**

Run: `npm install @tauri-apps/api`
Expected: Tauri frontend API available in `package.json`

- [ ] **Step 4: Create the Rust-side app entry and build config**

Implement `src-tauri/Cargo.toml`, `src-tauri/build.rs`, and `src-tauri/src/main.rs` with a minimal runnable Tauri app.

- [ ] **Step 5: Run the app shell once**

Run: `npm run tauri dev`
Expected: the app starts with a basic window and no Rust compile errors

## Chunk 2: Persistence and Native Commands

### Task 2: Add snippet persistence and command handlers

**Files:**
- Create: `src-tauri/src/commands.rs`
- Create: `src-tauri/src/store.rs`
- Modify: `src-tauri/src/main.rs`
- Test: manual verification through `npm run tauri dev`

- [ ] **Step 1: Define the snippet data model in Rust**

Create a serializable struct with `id`, `content`, `copy_count`, `created_at`, and `updated_at`.

- [ ] **Step 2: Implement install-directory-based data path resolution**

Read the current executable directory, ensure `data` exists, and target `data/clips.json`.

- [ ] **Step 3: Implement load and save logic for `clips.json`**

Handle missing file creation, normal JSON reads, and malformed-file backup plus reset.

- [ ] **Step 4: Add Tauri commands for list, create, and copy actions**

Expose commands that:
- return sorted snippets
- create a new snippet
- copy a snippet and increment `copy_count` only after clipboard success

- [ ] **Step 5: Verify persistence by hand**

Run: `npm run tauri dev`
Expected: adding a snippet creates `data/clips.json` and clicking a snippet updates its count

## Chunk 3: Window, Tray, and Shortcut Behavior

### Task 3: Add the floating panel behavior

**Files:**
- Create: `src-tauri/src/window.rs`
- Modify: `src-tauri/src/main.rs`
- Modify: `src-tauri/tauri.conf.json`
- Test: manual verification through `npm run tauri dev`

- [ ] **Step 1: Configure a single hidden panel window**

Set up a frameless, always-on-top window sized for a compact clipboard panel.

- [ ] **Step 2: Add tray icon and tray menu actions**

Support at least `Open` and `Quit`.

- [ ] **Step 3: Register the global `Ctrl + D` shortcut**

Toggle panel visibility from the shortcut handler.

- [ ] **Step 4: Add close-to-hide behavior**

Prevent app exit when the panel window is closed from the window chrome or escape flow.

- [ ] **Step 5: Verify desktop behavior**

Run: `npm run tauri dev`
Expected: tray icon is visible, `Ctrl + D` toggles the panel, and closing the panel hides it

## Chunk 4: Panel UI

### Task 4: Build the panel interface

**Files:**
- Modify: `src/App.tsx`
- Modify: `src/styles.css`
- Modify: `src/types.ts`
- Create: `src/lib/tauri.ts`
- Test: manual verification through `npm run tauri dev`

- [ ] **Step 1: Define TypeScript types matching the Rust payloads**

Add a shared frontend snippet type and command response helpers.

- [ ] **Step 2: Build the list UI sorted from backend data**

Render snippet rows with visible copy counts and multiline-safe content preview.

- [ ] **Step 3: Build the add-snippet interaction**

Add an `新增` trigger, inline input area, `Enter` to save, and `Escape` to cancel.

- [ ] **Step 4: Wire click-to-copy behavior**

Call the copy command, refresh the list, and close the panel after success.

- [ ] **Step 5: Verify the full user flow**

Run: `npm run tauri dev`
Expected: create, sort, copy, close, and refresh behavior all work end to end

## Chunk 5: Packaging and Documentation

### Task 5: Prepare installable output

**Files:**
- Modify: `src-tauri/tauri.conf.json`
- Create: `README.md`

- [ ] **Step 1: Configure Windows bundling for user-space installation**

Set bundle metadata, product name, icons, and installer settings that do not require elevation.

- [ ] **Step 2: Document runtime behavior and data location**

Explain shortcut usage, tray behavior, and that data is stored under `data/clips.json` in the install directory.

- [ ] **Step 3: Build the installer**

Run: `npm run tauri build`
Expected: Windows installer artifacts generated successfully

- [ ] **Step 4: Perform smoke installation validation**

Install the built package without admin rights and confirm the app launches for a standard user.

- [ ] **Step 5: Commit**

```bash
git add .
git commit -m "feat: add dev clipboard desktop app"
```
