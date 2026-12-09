# Lumenote for Windows · native Rust notebook

A local Markdown vault with editable Pages blocks, Markdown/Split/Preview modes,
clipboard screenshots, readable code panels, autosave, naming and page history.
The Mac app's graphite glass, lime emphasis and capsule controls are adapted in
Rust, with short hover/selection transitions and Windows reduced-motion support.

This is a Windows preview, **not complete Mac parity**. See [feature status](docs/FEATURES.md).

## Download / build

Download the ZIP from **Releases**, unzip it and run `Lumenote.exe` on Windows x64
with an OpenGL-capable driver. This preview is not signed. If Windows requests it,
install Microsoft's Visual C++ Redistributable.

To build, install Rust stable and Visual Studio Build Tools with Desktop C++ and
the Windows SDK:

```powershell
git clone https://github.com/cristiantorresf19191919/Lumenote-Windows.git
cd Lumenote-Windows
cargo test --locked
cargo run --release --locked
powershell -File scripts/package.ps1
```

No web server, Electron runtime or online account is required. Initial Cargo
builds download dependencies; writing and reading notes is offline.

## Write naturally, format deliberately

- **Pages** shows paragraphs, headings, code and images as separate native blocks.
  Click a paragraph to edit it, or Add paragraph to keep writing. Inline Markdown
  is rendered when the block is no longer being edited. This is block editing,
  not full attributed-text/WYSIWYG parity with the Mac app.
- **Markdown** edits source; **Split** shows source and preview; **Preview** is
  read-only. Selection formatting includes bold, italic, heading, lists, tasks,
  Transform to Code and Format cURL. Commands are formatted, never executed.
- Code panels highlight JavaScript, TypeScript, Java, Kotlin, JSON, basic shell
  commands and URLs, with different readable palettes for Dark and Light.
  Unicode text stays unchanged. Backticks inside code cannot close its fence.
- **Paste image** reads a screenshot from the Windows clipboard and stores a PNG
  in `attachments`. Ctrl+V also attempts image paste; the explicit button is the
  fallback if the desktop intercepts the shortcut. For Windows screenshots, use
  Win+Shift+S, complete the capture, then paste into your note. A video frame that
  was already captured black stays black—Lumenote does not bypass capture protection.
- Click the page name to rename its actual Markdown file. Duplicate names and
  reserved Windows filenames are rejected. Source content is not renamed.
- Changes save after a short pause. Prior content is kept under `.history`; restore
  retains another revision. Move to `.trash` is recoverable through that folder.

The default vault is `Documents/Lumenote`. Select another local folder under
**Vault folder**. To reuse Mac notes, copy the entire vault including attachments,
then open it here. Untouched blocks retain original source bytes. Existing local
attachment paths encoded with `%20` are decoded safely inside the vault.

## Local data and safety

Notes are plain UTF-8 `.md` files; history and trash remain inside the vault.
Settings live in the current user's config directory. No telemetry or uploads.
Paths are constrained to the chosen vault. Text is capped at 16 MiB per note;
clipboard images at 32 megapixels; displayed images have decode and texture limits.
Large images may pause briefly during initial clipboard conversion or decoding.

Source and settings writes use temporary files and atomic replacement. Open the
same vault in only one writer at a time; cross-process edit conflict resolution is
not yet implemented. Back up your vault independently of GitHub source updates.

Use `git pull --ff-only`, then rebuild, to get code updates. Your notes, screenshots,
preferences and app installation do not auto-sync through this repository.

## License

Original code: all rights reserved. Dependencies retain their own licenses.
Public source availability is not an open-source license grant.

## Windows glass refresh

App-selected dark/light themes now remain consistent when Windows uses another
appearance. Glass capsules have short hover, press and selection transitions;
reduced-motion preferences disable them. Filled slider tracks and readable value
controls improve precision. Original app icons are embedded in the executable
and window, with `app.ico` included for shortcuts. No idle decorative animation.

### Interface polish

Layered canvas lighting, illuminated native brand marks, animated tab indicators and finite content reveals share the app family design. Windows reduced-motion preference is respected; content reveals stop repainting after 320 ms.
