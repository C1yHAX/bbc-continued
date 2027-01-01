<p align="center">
  <img src="docs/banner.webp" alt="BBC Continued: ten mods, one launcher, your port" width="100%">
</p>

<p align="center">
  <a href="https://github.com/C1yHAX/bbc-continued/releases/latest"><img src="https://img.shields.io/github/v/release/C1yHAX/bbc-continued?style=flat-square&amp;labelColor=3a2459&amp;label=GitHub&amp;color=ff4d92" alt="Version on GitHub"></a>
  <a href="https://gitlab.com/c0d1ngf1eber/bbc-continued/-/releases"><img src="https://img.shields.io/gitlab/v/release/90896208?style=flat-square&amp;labelColor=3a2459&amp;label=GitLab&amp;color=ff4d92" alt="Version on GitLab"></a>
  <a href="https://github.com/C1yHAX/bbc-continued/releases"><img src="https://img.shields.io/github/downloads/C1yHAX/bbc-continued/BBC-Continued.exe?style=flat-square&amp;labelColor=3a2459&amp;label=Downloads&amp;color=ff9a4d" alt="Launcher downloads on GitHub"></a>
  <a href="https://github.com/C1yHAX/bbc-continued/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/C1yHAX/bbc-continued/ci.yml?branch=main&amp;style=flat-square&amp;labelColor=3a2459&amp;label=CI" alt="Tests"></a>
  <br>
  <a href="#mods"><img src="https://img.shields.io/badge/Windows-10_Mods-a05bff?style=flat-square&amp;labelColor=3a2459" alt="Ten mods"></a>
  <a href="#ports"><img src="https://img.shields.io/badge/Ports-14%2B-45e6c4?style=flat-square&amp;labelColor=3a2459" alt="Works with 14 ports and more"></a>
  <a href="#install"><img src="https://img.shields.io/badge/Launcher-EN_%C2%B7_DE_%C2%B7_ZH-a05bff?style=flat-square&amp;labelColor=3a2459" alt="English, German, Chinese"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-GPL--3.0-45e6c4?style=flat-square&amp;labelColor=3a2459" alt="GPL-3.0 license"></a>
</p>

<p align="center">
  <a href="https://bbc-continued.vercel.app/"><b>BBC Continued website</b></a>
  &nbsp;|&nbsp;
  <b>Download:</b>
  <a href="https://github.com/C1yHAX/bbc-continued/releases/latest">GitHub</a> ·
  <a href="https://gitlab.com/c0d1ngf1eber/bbc-continued/-/releases">GitLab</a>
  &nbsp;|&nbsp;
  <a href="#install">Install</a> ·
  <a href="#mods">Mods</a> ·
  <a href="#ports">Ports</a> ·
  <a href="#classic-mode">Classic Mode</a> ·
  <a href="#controls">Controls</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

<p align="center">
  <b>Join the RPN community</b> for BBC Continued updates, setup help and mod discussions.<br>
  <a href="https://discord.com/invite/nwwRcbG92f"><b>Join RPN on Discord</b></a>
  &nbsp;·&nbsp;
  <a href="https://fluxer.gg/B1jpDQW4"><b>Join RPN on Fluxer</b></a>
</p>

<div align="center">

[![ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/H5P82DEXYH)

</div>

BBC Continued is a mod pack for GTA VI on PC. It picks up where **BBC Mods 0.7.87** by fxceless ended: the mods run on the current PC ports, Classic Mode works in the places where it used to give up, and a new launcher installs, updates and sets up everything.

Each mod has its own switch, in the launcher and in the game under **Pause > Mod Settings**. The pack contains no game files, you need your own copy of the game.

<p align="center">
  <img src="docs/launcher-home.webp" alt="Start page of the launcher" width="49%">
  <img src="docs/launcher-mods.webp" alt="Classic Mode in the launcher" width="49%">
</p>

## Mods

| Mod | What it does | Default |
| --- | --- | --- |
| **Classic Mode** | Weapons work everywhere, every car can be taken, story characters are no longer protected, the bank holds more. [Eight switches](#classic-mode) | off |
| **First Person** | First-person view on foot and in vehicles, as the fourth camera view of the game | off |
| **Chainsaw** | Gas chainsaw in the melee slot of the weapon wheel, with its own sounds, vibration and adaptive triggers | on |
| **Custom Radio** | Spotify, YouTube, web radio and your own music in the radio wheel, on the phone and on radios in the world. A free Spotify account is enough | on |
| **Wardrobe and Character Swap** | Single pieces of clothing on and off in the loadout wheel, Lucia as Mandy or Vicki, 33 more outfits and pieces | on |
| **Trunk Wardrobe** | The safehouse wardrobe in the trunk of your car | on |
| **Salon Plus** | Keeps hair, beard and make-up, every salon offers every style | on |
| **Lucia Emotes** | A tab in the loadout wheel with 71 animations, 12 poses and 5 moods | on |
| **Body Studio** | Body and face with a live preview in the wardrobe, presets for you and for other characters | on |
| **Intimacy** | Scenes for adults (18+). Nothing of it appears until you turn it on | off |

**Mod Settings** is the menu for all of them. It sits below the settings in the pause menu, works with keyboard and controller and applies changes at once.

## Install

1. Extract the all-in-one ZIP into a separate folder and run `BBC-Continued.exe`. You can also download the launcher on its own.
2. Choose the folder you start the game from. The launcher finds most ports by itself.
3. Click **Install** to download and install the latest release, then **Play**.

Already have the full ZIP? Follow the manual steps below to use its files without another download.

The launcher speaks English, German and Simplified Chinese. Coming from BBC Mods? It saves the old files, replaces them and keeps your settings. **Installation > Remove** puts the folder back to how it was before.

Windows may warn about the program because it is not signed. `SHA256SUMS.txt` in every release lets you check your download.

<details>
<summary><b>Without the launcher</b></summary>

1. Close the game and unpack the ZIP into a separate folder.
2. Copy `mods` and `custom-radios` into the folder of your port. If the port has a `bin` folder, they belong beside `bin`, not into it. For Suspect and Coroq see [Ports](#ports).
3. Only for VODKA before 0.4.12 and old versions of LARP: put `older-ports\xinput1_4.dll` beside the program that runs the game.

</details>

## Ports

All ports use the same package. It works with ports that load mods early, with ports that load them shortly before the game starts, and with ports that have converted the game.

| Port | Folder for the mods | Good to know |
| --- | --- | --- |
| Vodka Continued | `mods` | Works with both renderers, **Native** and **Legacy** |
| VODKA and forks | `mods` | Before 0.4.12 the launcher adds a small loader |
| LARP, LarpCity | `mods` beside `bin` | Old versions get the loader as well |
| Larp More Better | `mods` | |
| Suspect | `%LOCALAPPDATA%\Suspect\mods` | Start Suspect once before you install |
| Coroq | `%LOCALAPPDATA%\Coroq\mods` | Switch on each BBC file in Coroq's own mod list |
| Palmline | `mods` | Confirm the BBC files when Palmline asks |
| WingVIn | `mods` | AMD cards only. Needs WingVIn 0.1.22 or newer. Mods that you switch off on WingVIn's own Mods page have to be switched on there again |
| Mandy, Darner, Tequila, Bogdy, Clancy, Yotikz | `mods` | |
| Others | `mods` | Recognized if they can load mods |

In the **Native** renderer of Vodka Continued the game's program is a little larger, and some mods of other authors switch themselves off there. If your save depends on one of them, check that it runs before you load the save. For a higher bank limit there is a switch in [Classic Mode](#classic-mode).

Played and tested with **Vodka Continued 1.1** in both renderers, also together with VISE and other mods. For the other ports, the launcher was checked with their folder layouts and the mods with their ways of loading. If something is wrong with yours, please [report it](#problems).

## Classic Mode

| Switch | Effect |
| --- | --- |
| **Free combat** | No place puts your weapon away: shops, clubs, showrooms, workshops, safehouses. Protected people can be hit |
| **Steal any car** | Every car can be taken with the normal break-in, also in showrooms and workshops, at races and at events |
| **Include armored vehicles** | Opens the vehicles below as well |
| **Story characters can die** | The other protagonist, companions and story characters can be hurt and killed |
| **Mission allies too** | People on your side in a mission can be targeted |
| **Free karma** | What you do no longer costs reputation or hurts relationships |
| **Reset karma to the maximum** | Best reputation and relationship when a save is loaded |
| **High bank limit** | The BuckMe account holds up to $999 million in every chapter |

**Armored vehicles stay locked.** Money transporters, armored police trucks and military armor (Stockade, Police Riot, Brigade, Ridgway, APC, Rhino Tank) behave as in the original game, even with **Steal any car**. They only open with their own switch, which is off unless you turn it on.

**Your money stays when you turn the bank limit off:** it remains high for as long as there is more in the account than the game allows. Only without BBC Continued does the game cut the account to its own limit when it loads a save, so spend the money before you remove the pack. Use one mod for this limit at a time, and leave **Unlock Cash Caps** in Menyoo off, it lowers the limit to $25 million.

## Controls

<details>
<summary><b>Wardrobe, emotes, trunk and Body Studio</b></summary>

- Open the loadout wheel (**LB** or **Tab**) and press **RB** or **Q** until **EMOTES** or **CLOTHES** appears.
- Stand behind your own car or the last one you drove and press the button that is shown to open the wardrobe.
- Body Studio is a tab in the wardrobe. Outside, look at someone and press **O**, or **LB** and **D-pad down**, to give them a preset.
- **Mod Settings > Undress > Lucia plays as** switches between Lucia, Mandy and Vicki.

</details>

<details>
<summary><b>First Person and Chainsaw</b></summary>

- **F4** switches the view. The camera selector of the game has it as fourth view: hold **D-pad down** and press **X**, or hold **Z** and press **Space**.
- The chainsaw is in the melee slot of the weapon wheel. Hold attack to rev and saw, hold aim as well for a wide sweep.

</details>

<details>
<summary><b>Custom Radio</b></summary>

| | Controller | Keyboard |
| --- | --- | --- |
| Next, previous track | **RB** + **D-pad right**, **left** | **Page Up**, **Page Down** |
| Play, pause | **RB** + **D-pad down** | **F6** |
| Volume | **RB** + click the right stick | **Home**, **End** |
| Next, previous own station | in the radio wheel or on the phone | **]**, **[** |

Stations are added in the launcher under **Mods > Custom Radio > Edit stations** or with `custom-radios\Edit-Radio-Stations.cmd`. Every folder with music in `custom-radios` becomes a station by itself. [More about music](mods/custom-radio/tools/HOW-TO-ADD-MUSIC.txt)

</details>

## Problems

1. Open the launcher and use **Installation > Repair** if it offers it.
2. Every module checks the game before it changes anything and stays off if something does not match. The reason is in the `logs` folder beside `mods`.
3. Open an issue with the `logs` folder, the name and version of your port and what you did last.

All switches are stored in `mods.ini` beside the `mods` folder, for Palmline in `mods\bbc`. Delete the file to start over.

## Build

Rust (stable, MSVC) and Python 3 on Windows:

```
cargo test --workspace
python tools/make-release.py dist
```

The build puts `BBC-Continued.exe` at the top level of `BBC-Continued-Mods-<version>.zip` and also saves it separately for launcher updates. Publish both files alongside the generated `catalog.json` and `SHA256SUMS.txt` on both mirrors.

A DLL of your own works as well: put it into `mods` and export `bbc_mod_init(base: usize, tls_index: u32)`. It is called right before the game starts.

## Project

BBC Continued is a joint project of **[C1yHAX](https://github.com/C1yHAX)** and **[c0d1ngf1eber](https://gitlab.com/c0d1ngf1eber)**. C1yHAX looks after [GitHub](https://github.com/C1yHAX/bbc-continued), c0d1ngf1eber after [GitLab](https://gitlab.com/c0d1ngf1eber/bbc-continued). Code and releases are the same in both places, and issues are welcome in either.

### Credits

- **fxceless** wrote BBC Mods, the base of this project.
- **mxft**, **Bd105**, **Elenedeath**, **kob-apps**, **Kino141**, **nullexxx** and **BulkCooper** contributed to it: companions and scenes, DualSense and vibration, radio and menu, the Strangers app, voices, Proton and Wine, and the Chinese translation. **MrManinBlack1337** helped with reports and logs.
- Animations come from clips by **Billyy**, **Anub** and **FlufyFox**, effects are adapted from **OCum Ascended**.
- **Mikamari** described the parts of the bank account in **Deep Pockets**.
- The launcher uses the fonts Anton and Barlow Condensed (SIL Open Font License).

### License

[GPL-3.0-or-later](LICENSE). BBC Continued is not connected to Rockstar Games or Take-Two Interactive. Grand Theft Auto is a trademark of Take-Two Interactive.
