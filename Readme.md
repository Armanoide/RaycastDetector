# Raycast Dialog Checker

A small Rust utility to detect if a **Raycast** dialog is currently open on macOS.  

This binary is designed for **key remapping workflows**, particularly with [AeroSpace](https://github.com/raycast/aerospace), to avoid sending keyboard shortcuts to Raycast when a dialog is open, preventing unwanted conflicts.

---

## Why This Exists

Raycast often uses global shortcuts (e.g., `Cmd-K`) to trigger commands. When a Raycast dialog is open, sending the same shortcuts can cause unintended behavior or conflict with other key remapping tools like **AeroSpace**.  

This tool provides a **simple, reliable way to check if Raycast has an open dialog**, so you can conditionally forward keys only when appropriate.

---

## How It Works

- Uses **macOS Accessibility APIs** to query the Raycast application (`com.raycast.macos`) for open windows.
- Checks if any window is present (indicating a dialog is open).
- Returns:
  - `true` → Raycast dialog is open.
  - `false` → No dialog is open.
- Exit code matches the result:
  - `0` → dialog open (success)
  - `1` → dialog not open (failure)

This can be called from scripts to decide whether to forward keys to macOS or handle them in your custom workflow.

---

