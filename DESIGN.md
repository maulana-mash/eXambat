# DESIGN.md: eXambat (eXam Browser & Assessment Tool)

> Reading this as: Dual-surface classroom proctoring suite (Windows native teacher browser console + Android locked exam browser) for teachers and students in bright classrooms, in a Swiss operational utility style with Charcoal and Terracotta identity, dial ENERGY 2 / RHYTHM 2 / MOTION 1.

## Product Identity & Mode

- **Brand Name:** **eXambat** (*eXam Browser & Assessment Tool*)
- **Surface Mode (Impeccable):** Operate. The interface disappears into the task: teachers open Google Forms, broadcast a session QR, monitor live violations, and approve student exits cleanly; students scan a QR, enter identity, and stay locked inside their exam.
- **Dial:** `ENERGY 2 / RHYTHM 2 / MOTION 1`
  - **ENERGY 2 (Balanced):** Architectural Charcoal (`#18181B`) chrome paired with Warm Ivory (`#FAF9F6`) surfaces and deliberate Vermilion Terracotta (`#C2410C`) accents gives unmistakable character far removed from generic blue/purple templates.
  - **RHYTHM 2 (Consistent with structural contrast):** Desktop splits a wide native browser canvas (~70%) against a structured proctor sidebar (~30%) with distinct Session QR, Live Roster, and Projector Modal compositions. Android steps cleanly through 4 full-screen states (Splash, Entry/Scanner, Identity, Locked Exam).
  - **MOTION 1 (Functional feedback only):** 150ms to 200ms state transitions for hover, panel toggles, and modal reveal. Zero endless pulses, zero floating loops, full `prefers-reduced-motion` support.
- **Identity Motif (Selected Variant B2):** Charcoal badge (`#18181B`) framing an ivory folded-corner exam checklist sheet (`#FAF9F6`) with a terracotta checked box (`#EA580C`) and sweeping terracotta-amber orbital ring wrapping the lower front to upper right. Zero emojis anywhere in UI.

## Color System (Verified WCAG AA >= 4.5:1)

Palette is capped at 2 core hues (Architectural Charcoal + Warm Ivory/Stone) and 1 deliberate action accent (Vermilion Terracotta), plus semantic status tokens strictly tied to live exam state (Approval Emerald, Violation Red, Exit Request Amber).

### Light Mode (Default for bright classrooms and projectors)

| Token | Hex | Role | Verified Contrast Proof |
|---|---|---|---|
| `--bg-canvas` | `#FAF9F6` | Warm ivory canvas | Ink `#18181B` on `#FAF9F6`: **16.83:1 (PASS)** |
| `--bg-surface` | `#FFFFFF` | Elevated cards, QR plate, inputs | Secondary `#52525B` on `#FFFFFF`: **7.73:1 (PASS)** |
| `--bg-chrome` | `#EFECE6` | Warm stone top tab strip | Secondary `#52525B` on `#FAF9F6`: **7.34:1 (PASS)** |
| `--border` | `#DDD8CE` | Structural warm hairlines | Clear boundary separation |
| `--ink-primary` | `#18181B` | Primary headings, labels, student names | 16.83:1 on canvas |
| `--ink-secondary` | `#52525B` | Captions, URLs, metadata | 7.73:1 on white |
| `--brand` | `#18181B` | Core Charcoal primary chrome and buttons | `#FAF9F6` on `#18181B`: **16.83:1 (PASS)** |
| `--accent` | `#C2410C` | Deliberate Terracotta primary session CTA and X mark | `#FFFFFF` on `#C2410C`: **5.18:1 (PASS)** |
| `--success` | `#15803D` | Student exit approval and G-Form submitted state | `#FFFFFF` on `#15803D`: **5.02:1 (PASS)** |
| `--danger` | `#B91C1C` | Violation siren, early exit stamp, stop session | `#FFFFFF` on `#B91C1C`: **6.47:1 (PASS)** |
| `--warning` | `#92400E` | Pending exit request badge and notice | `#FFFFFF` on `#92400E`: **7.09:1 (PASS)** |

### Dark Mode (Working toggle for low-light classrooms)

| Token | Hex | Role | Verified Contrast Proof |
|---|---|---|---|
| `--bg-canvas` | `#111114` | Main obsidian charcoal canvas | Ink `#FAF9F6` on `#111114`: **17.90:1 (PASS)** |
| `--bg-surface` | `#18181C` | Panel surfaces and inputs | Secondary `#A1A1AA` on `#18181C`: **6.91:1 (PASS)** |
| `--bg-chrome` | `#141418` | Top browser chrome | Distinct tonal separation |
| `--border` | `#2C2C34` | Hairline dividers | Visible on dark charcoal |
| `--accent` | `#F97316` | Deliberate luminous terracotta CTA | `#18181B` on `#F97316`: **6.32:1 (PASS)** |
| `--accent-hover` | `#FB923C` | Hover highlight on dark CTA | `#18181B` on `#FB923C`: **7.83:1 (PASS)** |
| `--success` | `#34D399` | Student exit approval fill on dark | `#042F2E` on `#34D399`: **7.53:1 (PASS)** |

*Note on QR Plates:* Even in Dark Mode, QR code containers keep a solid `#FFFFFF` quiet-zone plate with `#18181B` modules so student phone cameras decode reliably from the back of the classroom.

## Typography & Radius Decisions (R-31 Reasons)

- **Why system sans (`Segoe UI Variable Text` / `Segoe UI` on Windows, `Roboto` on Android):** Works 100% offline in LAN classrooms with zero layout shift (CLS = 0) and high legibility for dense Indonesian roster tables.
- **Why monospace (`Cascadia Mono` / `Consolas`) only for PIN, Session ID, and LAN IP:** Monospace carries real measurement/code data with `tabular-nums`, never used as decorative headings.
- **Why tiered border radii (`4px` badges, `6px` inputs, `8px` buttons/panels, `12px` modals):** Deliberate radius variation distinguishes inputs, controls, and overlays instead of uniform pill shapes (R-11).
- **Why selective elevation (`box-shadow` only on floating modals):** Flat warm hairlines keep the browser chrome and sidebar grounded so overlays stand out clearly (R-12).
- **Why Warm Ivory light default with full Obsidian dark toggle:** Classroom projectors wash out dark UIs, while teachers grading or testing in dim rooms benefit from dark mode (R-21, R-34).
- **Why B2 checklist-orbit vector icon + custom geometric inline SVGs:** Preserves the teacher's chosen checklist-orbit emblem while matching the Charcoal-Terracotta identity across Windows `.ico`, Android `mipmap`, and UI chrome with zero emojis (R-04, R-23, R-39).
- **Why Chrome-proportioned tab strip and expandable Site Info bar on Desktop:** Teachers routinely open multiple Google Forms, Drive sheets, Quizizz, and Kahoot tabs at once; proportional auto-shrinking tabs (`flex: 0 1 212px`, `min-width: 44px`), per-site favicons, a trailing `+` button hugging the last tab, and an omnibox Site Info bar preserve familiar browser muscle memory without leaving the proctor console (R-31).
- **Why vertically stacked 44dp SVG flashlight and camera toggles on Android scanner card:** Stacking the flashlight button on top and the camera toggle button directly below along the right margin keeps both controls completely clear of the centered QR viewfinder box while letting students pause CameraX immediately to save battery (R-03, R-04, R-31, R-39).
- **Why Chrome-patterned 3-dot quick menu, Bookmark Bar, and internal `cbt://settings` + `cbt://history` tabs with Global 3-Mode Theme:** Teachers preparing exams across Google Forms, Drive, and search engines need instant site-cache recovery without losing Google login, saved bookmark chips for class forms, searchable browsing history, and unified `PreferredColorScheme` syncing across the Windows frame, eXambat UI, and WebView2 websites (R-21, R-31, R-34).
