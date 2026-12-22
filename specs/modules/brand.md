# Module spec: the brand (BRD)

Owner: `subprojects/app` (the bundle), the repo's `README.md`. Status: **approved** by the owner 2026-12-21
(#66); built in VSA-17. After CMDMX's `brand.md` BRD-20..24 as amended there on 2026-12-21 (its VS8-02, #604).

## Purpose
CMVERSE wears the family's mark from the start: in the Dock, in Finder, in the About panel and at the top of the README.
The marks are drawn once, in the brand repo `Aottens/colourmotion` (`masters/`); CMVERSE takes copies and draws none of
its own, as CMDMX does.

## Acceptance criteria
- **BRD-01** **Copies, unchanged.** `subprojects/app/brand/` holds byte-for-byte copies of the brand repo's masters, so
  neither the repo nor CI renders an SVG: `cmverse.icns` as it is, `lockup.svg` ← `lockup-cmverse.svg` (for light
  backgrounds), `lockup-dark.svg` ← `lockup-cmverse-paper.svg` (for dark ones). A `README.md` there names the brand
  repo's commit they were taken from and where each came from. A change of the mark is a new copy, never an edit here.
- **BRD-02** **The app's icon.** `scripts/bundle-app.sh` copies `brand/cmverse.icns` to
  `Contents/Resources/AppIcon.icns` before it signs, and `Info.plist` has `CFBundleIconFile` `AppIcon`. Without the file
  it stops and says in plain words which file is missing; it never builds a bundle without its icon. Finder, the Dock,
  ⌘-Tab and *About CMVERSE* show the mark.
- **BRD-03** **The README** shows the lockup at its top through `<picture>`: `lockup-dark.svg` on GitHub's dark theme,
  `lockup.svg` on the light one, with `CMVERSE by Colourmotion` as its alternative text.

## Tests
- BRD-01..03: `scripts/check-brand.sh`, run in CI's app job after `bundle-app.sh`. It checks:
  - that the three files and the README are there, and that the `.icns` starts with `icns`;
  - that the bundle holds `Contents/Resources/AppIcon.icns`, identical to `brand/cmverse.icns`, and that `Info.plist`
    names it;
  - that `README.md` has the `<picture>` with both files.
  It fails on today's tree.
- BRD-02's stop: a test run of `bundle-app.sh` with the icon moved away fails with the message.
- The icon in Finder, the Dock and the About panel: screenshots in the build's hand check
  (`tests/manual/runs/<date>-VSA-17.md`).

## Out of scope
- Favicons, an og image and a social preview: they come with a website, which CMVERSE does not have yet.
- The DMG: VSA-14 ports CMDMX's `release.md` and checks the icon in its `check-dmg.sh` as well.
- The Windows icon (`.ico`): it comes with the Windows app (ADR-004), from the same brand repo.
- A mark drawn in this repo, or a change to one.
