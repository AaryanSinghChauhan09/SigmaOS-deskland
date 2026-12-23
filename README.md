# SigmaOS-deskland

Web browser-based desktop environment for SigmaOS — an in-browser window
manager, desktop surface, taskbar, and application launcher with IPC
integration for SigmaOS web applications.

## Features

- Window registry with create / focus / close / minimize / maximize /
  restore / snap-left / snap-right operations
- Desktop surface, taskbar, and application launcher (`web/index.html`)
- IPC bridge for SigmaOS web apps (`#![forbid(unsafe_code)]`,
  `GPL-3.0-or-later`)

## CLI

```
sigmaos-deskland create <title> <app_id> <width> <height>
sigmaos-deskland focus|close|minimize|maximize|restore <window_id>
sigmaos-deskland snap-left|snap-right <window_id>
sigmaos-deskland list
sigmaos-deskland launch <app_id>
```

## Verification

- `cargo build`
- `cargo test`
- `cargo clippy -- -D warnings`
- `cargo fmt --check`

## Documentation

Wiki documentation is available in the SigmaOS Wiki Staging repository:

- [SigmaOS Wiki Staging](https://github.com/AaryanSinghChauhan09/sigmaos-wiki-staging#SigmaOS-deskland) - Full Wiki documentation for all SigmaOS components

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-deskland)
- [SigmaOS project](https://github.com/AaryanSinghChauhan09/Sigma)
- [SigmaOS ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO)

## What's next

- Declared next milestone: Production web deployment
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-session-manager](https://github.com/AaryanSinghChauhan09/SigmaOS-session-manager) — XDG session manager (start/stop/save sessions)
- [SigmaOS-window-manager](https://github.com/AaryanSinghChauhan09/SigmaOS-window-manager) — Wayland-compatible tiling and floating window management
