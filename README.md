# SigmaOS-accessibility-manager

Desktop accessibility features for SigmaOS.

## Features

- **Accessibility Features**: Screen reader, magnifier, high contrast, text-to-speech, keyboard navigation, voice control, braille display
- **Feature Management**: Add, remove, enable, disable features
- **Configuration**: Per-feature configuration key-value pairs
- **JSON Persistence**: `$XDG_STATE_HOME/sigmaos/accessibility-manager.json`

## CLI

```
sigmaos-accessibility-manager add <id> <name> <kind>
sigmaos-accessibility-manager remove <id>
sigmaos-accessibility-manager enable <id>
sigmaos-accessibility-manager disable <id>
sigmaos-accessibility-manager list
sigmaos-accessibility-manager set-config <id> <key> <value>
sigmaos-accessibility-manager path
```

## Build & Test

```sh
cargo build
cargo test
```

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-desktop-accessibility](https://github.com/AaryanSinghChauhan09/SigmaOS-desktop-accessibility) — Desktop session helper for SigmaOS — Hyprland session doctor, config validation, wallpaper/theme management, lock/idle, session info (compositor itself is SigmaOS-wayland-compositor)
