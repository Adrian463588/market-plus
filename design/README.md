# Market Plus Design System & FigCraft Assets

- **Tooling**: ArtCraft FigCraft CLI `0.19.0` (`D:\ArtCraft\FigCraft\figcraft-cli.exe`, upstream `storytold/figcraft`)
- **Tokens**: [tokens.json](tokens/tokens.json)
- **Specs & Flows**: [screens.md](specs/screens.md), [user-flows.md](flows/user-flows.md)

## Native Editable FigCraft Documents
- [desktop-wireframes.figcraft](figcraft/desktop-wireframes.figcraft) — Desktop 1440px, Compact 1024px, Android 360dp low-fidelity wireframes & IA
- [desktop-hifi.figcraft](figcraft/desktop-hifi.figcraft) — Desktop 1440×900 Light/Dark, 1024×768 Compact, and Mandatory Component/State Matrix
- [android-hifi.figcraft](figcraft/android-hifi.figcraft) — Android 360dp & 412dp Material 3 Light/Dark frames

## Reproducible Build & Export Commands (PowerShell)
```powershell
node design/scripts/generate-figcraft.mjs
$fc = "D:\ArtCraft\FigCraft\figcraft-cli.exe"
& $fc run design/scripts/desktop-wireframes.json --out design/figcraft/desktop-wireframes.figcraft
& $fc run design/scripts/desktop-hifi.json --out design/figcraft/desktop-hifi.figcraft
& $fc run design/scripts/android-hifi.json --out design/figcraft/android-hifi.figcraft
& $fc export design/figcraft/desktop-wireframes.figcraft --out design/exports/wireframes --format png
& $fc export design/figcraft/desktop-hifi.figcraft --out design/exports/desktop --format png --page "01 - Desktop Light (1440 / 1024)"
& $fc export design/figcraft/desktop-hifi.figcraft --out design/exports/desktop --format png --page "02 - Desktop Dark & State Matrix"
& $fc export design/figcraft/desktop-hifi.figcraft --out design/exports/desktop --format svg --page "01 - Desktop Light (1440 / 1024)"
& $fc export design/figcraft/android-hifi.figcraft --out design/exports/android --format png
```
