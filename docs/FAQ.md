# FAQ and troubleshooting

## Is this an official Rockstar or Take-Two application?

No. It is an unofficial third-party project and is not affiliated with, endorsed by, or sponsored by Rockstar Games or Take-Two Interactive.

## Which operating systems are supported?

The published application release documented here targets Windows 10/11 64-bit. Do not treat experimental workflows or branches as supported releases unless a corresponding release asset is published and validated.

## Does the application require installation?

No installer is required for the portable Windows package. Download the ZIP, extract it to a normal folder, and run `GTA-VI-Save-Transfer.exe`.

## Does it upload my save files?

The documented scanning, parsing, backup, and transfer operations are local. The optional update checker contacts the project's GitHub Pages manifest and may download a release ZIP. The application does not upload save files as part of its normal workflow.

## Why is my runner not detected?

The known runner list contains path candidates, not every possible installation. A runner may use a custom, renamed, or changed path. Use **Choose...** to select the actual data folder and confirm that it contains the expected title/user/SCID save structure.

## What does validation mean?

Validation means that the application recognized the expected container structure and selected basic ASAV fields. It is not a guarantee that all save semantics are correct or that a runner will load the save.

## Why does a transferred save fail to load?

Runner builds and save formats can differ. Restore the destination backup, confirm that the source save is intact, and test only with a disposable copy. When reporting the issue, include the exact runner name/build, application version, and reproducible steps. Do not attach private save files or personal paths to a public issue.

## Can I transfer while the game is running?

No. Close the game and both relevant runners before scanning or transferring to reduce the risk of files being changed while the application reads or writes them.

## Where are destination backups stored?

The default documented location is:

```text
%USERPROFILE%\\Documents\\GTA VI Save Transfer\\Backups
```

Keep a separate independent backup of important saves as well.

## Is the updater digitally signed?

The updater verifies the downloaded ZIP against a SHA-256 digest in the release manifest. This is an integrity check, not a digital signature.

## Why is my update unavailable?

Check your network connection and the [latest Releases page](https://github.com/xHYBH/GTA-VI-Save-Transfer-Manager/releases/latest). Do not bypass checksum verification or install an archive from an unofficial source.

## Which languages are available?

The shipped interface is currently English only. Arabic, right-to-left layout, and additional languages are planned, but are not included in version 0.1.8. See [Localization](LOCALIZATION.md).


## How do I restore a backup?

Choose the destination save folder first, then select **Restore Backup…** and choose a backup folder under your Documents backup directory. The application verifies the manifest, confirms the backup belongs to the selected destination runner, and checks every listed SHA-256 value before writing. It creates a separate safety backup of the current destination before restoring. Only files listed in the selected backup are overwritten; unrelated destination files are left in place.

Do not restore while the game or runner is using the save directory. Keep an independent copy of valuable saves.
