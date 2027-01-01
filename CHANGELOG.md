# Changelog

## 1.0.4 (2027-01-01)

- The launcher recognizes **WingVIn**. Its own window can stay open while you install or change switches, only the game has to be closed.
- **Mod Settings** in the pause menu works in WingVIn. Before, it asked whether you want to exit the game.
- In WingVIn without VISE, the **Clothes** tab of the loadout wheel showed the wrong items. The mods now find the state of the game there as well, which the emotes, the trunk wardrobe and the live preview in Body Studio need too.

## 1.0.3 (2026-12-31)

- The mods work with the **Native** renderer of Vodka Continued. With several mods, streets and buildings were often missing there and the graphics card could stop. The cause is in the renderer: it depends on where Windows puts the memory of the game, and every mod moves it a little. BBC Continued now keeps the critical addresses free, which helps all other mods as well.
- The default keys and the pictures of the phone app are right in the native renderer too.
- New switch in Classic Mode, **High bank limit**: the BuckMe account holds up to $999 million in every chapter of the story. It is off by default. Turning it off costs no money, the limit stays high for as long as there is more in the account than the game allows.
- Custom Radio: with Spotify as the station, films and videos in the browser are left alone. A browser is only paused and turned down after it has shown the Spotify web player.
- Several mods can change the same place of the game at the start without disturbing each other.
- The ZIP contains the launcher as well.

## 1.0.2 (2026-12-30)

- The large button says Update when the launcher or the mods have a new version. Nothing is updated before you click it, and "Play without update" starts the game right away. Updating on opening can be switched on in the settings.
- A download that breaks off goes on with the other server instead of starting again.
- The whole page grows with the window, so nothing sits small in a corner when it is maximized.
- If the launcher is closed in the middle of an installation, the files it had saved are kept and Repair finishes the job.
- Ports that are started by a script also start from folders like `LARP (1)`.
- Mods that are not installed are no longer counted as on.
- The game can also be started if the pack was copied by hand or a file is missing.
- Files that were edited by hand and saved in an older text format are read correctly: `mods.ini`, the radio stations and the scene keys. Before, the game could reset the settings in them.
- The launcher only says that everything is up to date once it has checked, and own keys are only replaced by a preset after a question.

## 1.0.1 (2026-12-30)

- The launcher recognizes an installed version of BBC Mods, shows its number and offers the update.
- The start page and the mods page show correctly which mods are on. In 1.0.0 every mod was shown as off, although its switches worked.
- Switches are only indented if they depend on another switch.
- Downloads that break off are tried again for up to 25 seconds before the launcher moves on to the other server.

## 1.0.0 (2026-12-30)

The first release, based on BBC Mods 0.7.87 by fxceless.

### Classic Mode

- Weapons can be drawn, aimed and fired in showrooms, workshops, clubs, shops and safehouses, also where the game locks the weapon wheel or puts the weapon away.
- Cars in showrooms, workshops and garages and the cars of races and events can be taken with the normal break-in.
- Armored vehicles keep their locks. The new switch **Include armored vehicles** opens them and is off by default.

### Ports

- One package for Vodka Continued, VODKA, LARP, Larp More Better, Suspect, Mandy, Coroq, Darner, Tequila, Bogdy, Clancy, Yotikz, Palmline and every other port that can load mods.
- The mods also start in ports that load them late and in ports that have converted the game.
- Functions that a port or another mod has changed already are shared instead of skipped. VISE and BBC Continued work side by side.
- `xinput1_4.dll` is only needed for old versions of VODKA and LARP.

### Launcher

- New launcher in English, German and Simplified Chinese. It installs, updates, repairs and removes the pack, saves the files it replaces and keeps your settings.
- All switches, radio stations, body presets, scene keys and texture patches are in one place.
- An existing BBC Mods installation is recognized and taken over.

### Other changes

- The chainsaw has new sounds.
- BBCVIHook is no longer part of the pack. An installed one keeps working.
- Mods that were switched off in a port stay off after an update.
