# AETHER design system

Single source: `ui/aether.css` (+ `ui/common.js` for icons/logo). The chrome (`chrome.html`) and sidebar (`sidebar.html`) are assembled at build time (`src/app.rs::assemble`) by inlining the CSS and JS, so there are no runtime requests and no external assets or fonts.

| Token group | Names |
|---|---|
| Colour | `--bg-0…3` (obsidian → raised), `--line`, `--line-2`, `--text`, `--text-2`, `--text-3`, `--accent` (user), `--accent-2` (cyan), `--ok`, `--warn`, `--danger` |
| Spacing | `--s1…s7` = 4, 8, 12, 16, 24, 32, 48 px |
| Radius | `--r1` 6, `--r2` 8, `--r3` 12 px; pills 99px |
| Type | Segoe UI Variable (display/text), Cascadia Code (mono); `--fs-xs…2xl` = 11, 12, 13, 15, 20, 34 px |
| Elevation | `--shadow-2`, `--shadow-3`; glass surfaces use `backdrop-filter: blur(10px)` only on the New Tab cards |
| Motion | `--dur-1/2/3` = 120/200/320 ms; `--ease` (decelerate), `--spring` (small overshoot) |
| Density | `data-density=compact` changes `--h-ctl`, `--h-tab`, `--h-row` |

Themes switch via `data-theme` on `<html>` (midnight, obsidian, arctic, cyber, oled, light). Motion mode via `data-motion` (full / reduced / off); the OS "reduce motion" setting downgrades *full* to *reduced*. `html.paused` (set while the window is hidden) pauses all CSS animation.

Components: `.icon-btn`, `.btn` (+ `.primary`, `.danger`, `.small`), `.input`, `.switch`, `.card`, `.glass`, `.badge`, `.kbd`, `.row`, `.empty`, `.skeleton`, `.toast`, popovers (`.pop`, `.mi`), modal. Icons are inline SVG from one 24-px stroke set (`ICONS` in `common.js`); the logo is `logo()` (hexagon ring, "A", node).

Rules: transform/opacity for motion; page-controlled strings always go through `esc()` or `textContent`; no external requests.
