# Runner paths and discovery

The scanner never trusts a candidate path by name alone. It appends the expected GTA VI title/user/SCID structure and accepts the path only when the confirmed save root exists.

```text
<data>\\7952987A\\saves\\0009000000000001\\00000000-0000-0000-0000-00007952987a
```

## Known Windows candidates

| Runner | Known candidate pattern |
|---|---|
| VODKA | `%APPDATA%\\app.skuza.vodka\\data`, launcher `paths.dataDir`, `%LOCALAPPDATA%\\larp\\data`, portable `vodka\\data` |
| TEQUILA | `<installation>\\TEQUILA\\runner\\data`, `<installation>\\tequila\\runner\\data`, `%LOCALAPPDATA%\\tequila\\data` |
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

## All-drive search

`Scan All Drives` enumerates mounted Windows letters from `A:` to `Z:` and performs a bounded directory walk. It skips common system-heavy folders such as `Windows`, `$Recycle.Bin`, `System Volume Information`, `node_modules`, and `.git`. It does not recursively read save files during path discovery; the parser reads files only after the user scans a confirmed source folder.

Custom or newly renamed runners should be selected with **Choose...**. The selected folder must contain the confirmed structure above.

## Sources

The runner list and path conventions were compared with the public `gta6-save-to-anything` runner table and the public GTA VI save path references. Paths can change between unofficial builds, so manual selection remains part of the design.
