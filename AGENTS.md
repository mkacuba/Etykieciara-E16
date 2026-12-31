# AGENTS.md - Etykieciara-E16

## Architecture and platforms
- **Frontend editor (`src/`):** Svelte 5 (use Svelte Runes only: `$state`, `$derived`, `$effect`, `$props`; do not use legacy `export let` or `$:`), TypeScript 5.9 (strict), Zod v4, Bootstrap 5.3, Sass, Fabric.js v7, `jsbarcode`, `qrcode-generator`, `pdfjs-dist`, and `d3-dsv`.
- **Printing and web backend (`server/`):** A **Rust** server that sends **PWG Raster** jobs to the local **CUPS queue (`Katasymbol_E16`)**. The `supvan-cups` driver handles the Bluetooth connection.
- **Desktop app (`src-tauri/`):** Built with **Tauri** (Rust) and using the same local `Katasymbol_E16` print queue.
- **Mobile and inherited dependencies:** On phones, the app runs in a web browser. The `@mmote/niimbluelib` and `@capacitor/*` dependencies come from the upstream editor and are not the primary E16 printing mechanism.

## Context and search efficiency
- **Never read, search, or edit `src/styles/mdi_icons.ts`.** It is generated automatically by `npm run gen-mdi-list` and is very large.
- **Do not scan build output or dependency directories:** `node_modules/`, `dist/`, `server/target/`, and `src-tauri/target/`.
- **`package-lock.json`:** Skip it for routine tasks. Read it only when changing dependencies or diagnosing `npm ci`.
- **Icons and assets:** Do not ignore image files when working on the web UI or desktop app configuration.

## Working directory and verification commands
Run all npm commands from the repository root:
- **Frontend types and linting:** `npm run sv-check` and `npm run lint`
- **Formatting:** `npm run format-all` (Prettier automatically skips `src/styles/mdi_icons.ts`)
- **JavaScript tests:** `node --test tests/*.test.mjs`
- **Rust backend and desktop tests:** From the repository root, run `cargo test --locked --manifest-path server/Cargo.toml` and `cargo test --locked --manifest-path src-tauri/Cargo.toml`.

## Response and code style
- Keep responses concise and provide ready-to-use code without unnecessary introductions.
- When editing existing files, show only the changed sections (a diff) or point to the specific functions, unless asked for the complete new file.
