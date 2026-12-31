# ADR 0001 — Migrate the desktop application incrementally to Rust

Accepted for the mkacuba fork. Keep the existing web editor usable throughout
the migration. The end goal is a Rust desktop application including the UI.
The existing Windows Tauri wrapper is a reference for integration work.
Choose a native UI toolkit after testing canvas interaction and text layout.

## Supported printer

The only supported printer is the Supvan/Katasymbol E16. Preserve the NiimBlue
editor layout, tools, preview and interactions throughout the migration.
Adapt printer controls to the E16. Exclude NIIMBOT support, other SUPVAN
models and general-purpose printer selection from the target application.

## Original upstream baseline and first hardware test

Start with 937200f (2026.10.0, NiimBlueLib 0.49.1). Run `npm ci`,
`npm run sv-check`, `npm run lint`, `npm run build` and
`npm run preview -- --host 127.0.0.1 --port 5173 --strictPort`.

1. Open the preview in a desktop browser. Create a label matching the loaded
   media. Add “Zażółć 123”, a border and a line near one end to show orientation.
   Export and reopen the project. Compare text, dimensions and placement.
2. Record browser version and which controls appear in PrinterConnector.
   Choose Bluetooth or serial and press the power button. Record discovery,
   connection and model identification separately. A missing browser API
   leaves protocol compatibility unknown.
3. After successful identification and operator confirmation, print one copy.
   Check dimensions, clipping, orientation, legibility and feed. Record errors
   without device identifiers. Test the CUPS path separately as a control.

Initial Linux check: build and static checks passed. The Katasymbol_E16
queue uses local IPP. With supvan-printer-app stopped, the user reported
a timeout waiting for 0xC2 during initial negotiation. The user selected Web Serial over Bluetooth Classic RFCOMM.
The user confirmed successful physical output through the existing CUPS
queue. Output from the new desktop integration still needs a hardware test.

NiimBlueLib 0.49.1 uses a 55 55 header and expects In_Connect (0xC2) after
Connect (0xC1). The installed SUPVAN driver's supvan-proto uses 7E 5A and
routes E16 to PrintProfile::ESeries. This suggests incompatible protocols.
Use this result as the baseline for replacing the NIIMBOT connection path.

## Delivery sequence

- Capture reference projects and exported images before changing behavior.
- Add a Rust crate for physical units and raster dimensions. Compare against
  the editor at the same DPI, including rounding at fractional millimetres.
- Prototype printing through the existing Katasymbol_E16 CUPS queue with
  a dry run. Verify the destination before submission. If unavailable or
  mismatched, stop and show an error. Never fall back to the system default.
  Test with another printer set as default and verify it receives no jobs.
- Replace NIIMBOT controls and connection logic with the E16 workflow.
  Remove unused printer dependencies after checking editor and file imports.
- Keep the current renderer while introducing Rust raster processing behind
  a switch. Compare output to fixtures before enabling it by default.
- Migrate project loading, editing and rendering in small increments. Keep
  original files intact and test import, undo, fonts, barcodes and rotation.
- Replace the desktop UI only after visual and workflow parity checks.
  Consider direct E16 access only if required by a tested E16 feature.

Use one focused branch and PR per change. Run the existing checks and, once
Rust crates land, cargo fmt --check, clippy and tests in CI. Keep a working
fallback for each migration step. Revert the individual change if parity fails.
