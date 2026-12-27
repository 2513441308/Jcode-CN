# Jcode Desktop app icon

The application icon is a red geometric **J** on a yellow-to-blue gradient
rounded square:

- `icon-1024.png` — 1024×1024 RGBA raster used by the Linux, FreeBSD, Windows
  and macOS packaging scripts.
- `icon.svg` — vector source matching the raster.
- `icon.ico` — multi-size Windows icon (16–256 px), embedded into
  `jcode-desktop.exe` as resource ID 1 by `build.rs` via
  `packaging/windows/jcode-desktop.rc`.
- `../icons/jcode.svg` — the same design as a 512-unit in-app mark used for the
  Jcode account logo, assistant avatar and sign-in screen.

Regenerate all of the above from the desktop root:

```sh
python scripts/generate-app-icon.py
python -m unittest tests.test_brand_assets
```

The generator draws the gradient, the J, its shadow and the rounded corners
with Pillow; the SVG files are written from the same geometry so the raster and
vector stay in sync.
