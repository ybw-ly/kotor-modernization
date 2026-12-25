# KOTOR Resolution Patcher

Windows GUI patcher for **Star Wars: Knights of the Old Republic (KOTOR 1)** widescreen setup.

It automates the same core workflow people usually do manually:
- Download the editable `swkotor.exe` package from DeadlyStream.
- Apply the UnWIS-style binary patch values for your selected resolution.
- Update `swkotor.ini` (`[Graphics Options]` width/height).
- Download and install the matching WSGF HUD/UI pack into `Override`.

## What This Tool Does

- Validates selected game folder (`swkotor.exe` + `swkotor.ini`).
- Creates a backup before replacing `swkotor.exe`.
- Applies the executable binary edits needed for custom resolutions.
- Writes `Width` and `Height` in `[Graphics Options]` only when needed.
- Downloads and extracts the selected HUD pack to `Override`.
- Keeps a visible activity log in the app.

## Patch Source / Credits

- **Executable patch concept and values**: based on the UnWIS patch workflow.
- **Editable executable source**: DeadlyStream download page.
- **HUD/UI packs**: WSGF packs.

Thanks to the original community work:
- Sweetz (old username: Stevedroid)
- Malakaius
- UnWIS

## Requirements

- Windows 10/11
- KOTOR 1 PC installation (1.03 executable expected)
- Internet connection (for EXE and HUD pack downloads)

## Usage

1. Launch `kotor-patcher.exe`.
2. Select your KOTOR install folder.
3. Pick a resolution/HUD pack.
4. Click `Patch Game`.
5. Start the game and select the same resolution in in-game settings.

## Safety Notes

- Always keep backups of your game files.
- Use one KOTOR EXE patch path at a time.
- If you previously applied other EXE patches, restore a clean `swkotor.exe` first.
- This tool is community-maintained and not affiliated with LucasArts, BioWare, Disney, or Aspyr.

## Build From Source

```powershell
git clone https://github.com/yourusername/kotor-patcher.git
cd kotor-patcher
cargo build --release
```

## License

MIT. See `LICENSE`.
