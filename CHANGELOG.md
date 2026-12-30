# Changelog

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
