# Runner paths and discovery

The scanner does not trust a candidate path based on its name alone. It appends the expected title/user/SCID save structure and accepts a location only when the expected save root is present.

```text
<data>\\7952987A\\saves\\0009000000000001\\00000000-0000-0000-0000-00007952987a
```

## Known Windows path candidates

The names below are path-discovery hints used by the application. They are not a compatibility certification, endorsement, or guarantee that a particular runner build is current or will load a transferred save.

| Runner / family | Known candidate pattern |
|---|---|
| VODKA | `%APPDATA%\\app.skuza.vodka\\data`, launcher `paths.dataDir`, `%LOCALAPPDATA%\\larp\\data`, portable `vodka\\data` |
| TEQUILA / Quila Launcher | `<installation>\\TEQUILA\\runner\\data`, `<installation>\\tequila\\runner\\data`, `%APPDATA%\\app.tequila.launcher\\data`, `%APPDATA%\\app.quila.launcher\\data`, `%APPDATA%\\quila-launcher\\data`, and matching `%LOCALAPPDATA%` candidates |
| Victory / VIctory-xmem / victory-rx580 | `%LOCALAPPDATA%\\victory\\data` |
| Mandy | `%LOCALAPPDATA%\\Leonida\\d3d12\\data` |
| Vodka Continued | VODKA locations and selected portable `data` folders |
| LarpCity / MiniXS / larp-amd / Gimmzy | `%LOCALAPPDATA%\\larp\\data` and portable `data` folders |
| victory-bogdy | `%LOCALAPPDATA%\\VIctoryBogdy\\data`, `%LOCALAPPDATA%\\victory\\data` |
| JustCity | `%LOCALAPPDATA%\\JustCity\\data` |
| Darner | `%LOCALAPPDATA%\\darner\\data` |
| ReVIctory | `%LOCALAPPDATA%\\revictory\\data` |
| ReVictory-RDNA3 | `%LOCALAPPDATA%\\larp\\data` and portable `data` folders |
| kestrel-next | `%LOCALAPPDATA%\\kestrel-next\\data`, portable `native\\data` |
| Leila | `%LOCALAPPDATA%\\Leila\\data` and portable `data` |
| ReVive | `%LOCALAPPDATA%\\VictoryX\\game\\data` |
| vodka-rdna | `%APPDATA%\\app.vglalala.vodka-rdna\\data` |
| DarlingLucia | `%LOCALAPPDATA%\\DarlingLucia\\data` |
| Kelvaroq | `%LOCALAPPDATA%\\Kelvaroq\\data` |
| Suspect | `%LOCALAPPDATA%\\Suspect\\data`, `Suspect\\native\\home\\data`, legacy `VIctorySuspect\\data` |
| coroq | `%LOCALAPPDATA%\\Coroq\\data` |
| CNF-Larp variants | `%LOCALAPPDATA%\\CNF-Larp-Community\\data`, `CNF-Larp-AMD\\data`, `CNF-Larp\\data` |
| yotikz / clancy-larp / larp-more-better / vcrr / Palmline | Portable `data` folders plus known local candidates where available |
| WingVIn | `WingVIn\\saves` next to the launcher, `wingvin\\saves`, or a portable `saves` folder |
| SHADDER | `SHADDER\\data`, `shadder\\data`, or a portable `data` folder next to the launcher |
| KytyPS5 | `KytyPS5\\_SaveData`, `kyty\\_SaveData`, or a portable `_SaveData` folder next to the emulator |

## What the scanner confirms

- The scanner enumerates mounted Windows drive letters from `A:` through `Z:`.
- The all-drive search performs a bounded directory walk and skips common system-heavy folders such as `Windows`, `$Recycle.Bin`, `System Volume Information`, `node_modules`, and `.git`.
- Path discovery does not recursively parse every save file. Save parsing occurs after the user scans a confirmed source folder.
- A candidate is accepted only after the expected save-root structure is found.

## What the scanner does not confirm

- It does not certify that a runner is safe, maintained, or compatible with every save.
- It does not guarantee that a transferred save will load in-game.
- It does not guarantee that every custom or future runner path is known.
- It does not replace manual inspection of the source and destination paths.

Use **Choose...** for custom, renamed, or newly released runners. The selected folder must contain the expected save structure.

## Sources

Runner names and path conventions are based on public runner path references and the public `gta6-save-to-anything` project. Paths can change between unofficial builds; manual selection remains part of the design.
