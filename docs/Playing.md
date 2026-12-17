# Playing

[Back to the README](../README.md)

- [Starting the game](#starting-the-game)
- [Game modes](#game-modes)
- [Controls](#controls)
- [Pausing, saving and forfeiting](#pausing-saving-and-forfeiting)
- [Video settings](#video-settings)
- [Quality-of-life settings](#quality-of-life-settings)
- [Widescreen (Mode 48)](#widescreen-mode-48)
- [Pre-rendered soundtrack](#pre-rendered-soundtrack)
- [Keyboard shortcuts](#keyboard-shortcuts)
- [Debug cheats](#debug-cheats)
- [Startup flags](#startup-flags)

## Starting the game

**With the Builder:** Double-click **StreetsOfRageRecompilation** to launch the
game directly, or **StreetsOfRageRecompilation Launcher** to open a window with
all configuration and launch options.

**Built by hand:** Run either script below from the repository root (on Windows,
use `py .\scripts\NAME.py`). `play.py` opens the same launcher window, while
`run.py` launches the game immediately and forwards any extra arguments as
[startup flags](#startup-flags):

```bash
./scripts/play.py
```

```bash
./scripts/run.py
```

**On PS5:** Select the game tile on the home screen. See
[Building for PlayStation 5](BuildingPS5.md#playing-on-the-console) for the
console-specific differences.

## Game modes

Alongside the original 1-player and 2-player campaigns, the mode menu adds
several new options:

- **1 PLAYER AI ASSIST:** A two-player campaign with
  [the symbolic AI](DeveloperJourney.md#1-player-ai-assist) as your partner.
  Pick your fighter first, then pick the `COMPUTER` partner. This option appears
  only when the game can locate the AI package.
- **CONTINUE:** Resumes a saved run (see [Saving](#saving)). When no save
  exists, the entry is dimmed and skipped by the cursor.
- **EXTRA:** Houses the bonus game modes (see [Survival mode](#survival-mode)
  and [GTA 6](#gta-6)).
- **OPTIONS:** Always sits directly above QUIT.
- **QUIT:** Exits the game cleanly.

### Survival mode

Open **EXTRA > SURVIVAL MODE**, choose 1 or 2 players and a stage, and select
**START**. Each player enters their initials (pre-filled with the last initials
used here, or those configured under QUALITY-OF-LIFE) and chooses a character.
The selected stage (any except Round 7, the elevator) serves strictly as the
backdrop: the camera remains locked where the round starts, with no floor pits.

- Every player gets 3 lives and zero continues regardless of OPTIONS, and
  mid-game joining is disabled.
- Randomized regular enemies spawn endlessly from both sides—across every enemy
  type and palette variant: 1 at first, 2 after the first defeat, 3 after three
  defeats, and one additional enemy every two defeats after that, up to 16 at
  once.
- Each defeated enemy awards 1 point to whoever landed the final blow, shown as
  that player's score.
- One in six enemies drops an apple, chicken, knife, pipe, or bottle.
- There is no timer, no police special, and SAVE AND QUIT is disabled.

Once all players run out of lives, the game displays the final tally and returns
to the SURVIVAL MODE screen. Regardless of stage, the top three scores for 1P
and 2P (using the combined team score) are saved with their initials in
`survival.yaml` next to `controls.yaml` and shown on the SURVIVAL MODE screen.

### GTA 6

**EXTRA > GTA 6** is a tongue-in-cheek solo bonus mode: play through the full
campaign—bosses included—driving the police car instead of a fighter. Pick any
character on the select screen (only the car appears in-game):

- Any enemy or boss touched by the car is defeated instantly.
- The car moves at three times Blaze's walking speed and never turns around
  (moving backward puts it in reverse). It cannot punch, jump, or pick up
  food or weapons, though Special still calls in the police barrage.
- It still takes damage, gets knocked down, loses lives, and falls into pits
  just like a regular fighter.
- Mid-game joining and SAVE AND QUIT are disabled, and scores do not qualify
  for the high-score table.

## Controls

Each player can choose between two control schemes:

- **ORIGINAL 3** (default): Matches the classic three-button layout—Special,
  Punch, and Jump. Punch doubles as item pickup, and Punch+Jump performs a back
  attack.
- **ENHANCED 6**: Adds dedicated **Back Attack**, **Pick Item**, and **Throw
  Knife** buttons. Punch never picks up items, and pressing Punch while holding
  a knife always stabs rather than throwing it.

### Keyboard

| Action                   | Player 1                           | Player 2        |
| ------------------------ | ---------------------------------- | --------------- |
| Directions               | Arrow keys                         | `W` `S` `A` `D` |
| Special (police call)    | `Z`                                | `H`             |
| Punch                    | `X`                                | `J`             |
| Jump                     | `C`                                | `K`             |
| Back Attack (ENHANCED 6) | `V`                                | `Y`             |
| Pick Item (ENHANCED 6)   | `B`                                | `U`             |
| Throw Knife (ENHANCED 6) | `N`                                | `I`             |
| Start                    | `V` (ORIGINAL 3), `M` (ENHANCED 6) | `L`             |

### Gamepad

By default, Player 1 claims the first connected gamepad and Player 2 claims the
next, though you can assign specific devices manually. Here is the default
ENHANCED 6 layout:

<p align="center">
 <img src="6buttons.webp" alt="ENHANCED 6 gamepad layout">
</p>

Under ORIGINAL 3, Special moves to `R1`/`RB`.

### Changing them

Open **OPTIONS > CONTROLS** and select **PLAYER 1** or **PLAYER 2**:

| Entry             | What it does                                                                     |
| ----------------- | -------------------------------------------------------------------------------- |
| SCHEME            | Switch between ORIGINAL 3 and ENHANCED 6                                         |
| DEVICE            | AUTO (first available gamepad), a specific connected gamepad, or NONE            |
| BIND GAMEPAD      | Prompts for a button press for each action in sequence                           |
| BIND KEYBOARD     | Prompts for a key press for each direction, action, and Start in sequence        |
| JOYSTICK DEADZONE | Visualizes the left analog stick and tilt; Left/Right adjusts the deadzone       |
| BACK              | Return to CONTROLS                                                               |

Any keyboard or gamepad can navigate these menus: move with arrow keys, the
D-pad, or either player's movement keys; confirm with Enter, the South button,
or any Punch, Jump, or Special binding; and go back with Start or Esc.

During rebinding, any key or button already assigned to an earlier action is
rejected, and pressing Start (on any gamepad) or Esc cancels without saving
changes.

Controls are saved immediately to
`~/.config/StreetsOfRageProject/controls.yaml` (on Windows,
`%USERPROFILE%\.config\StreetsOfRageProject\controls.yaml`). All other user
configuration files live in the same directory.

## Pausing, saving and forfeiting

Pressing Start pauses the game and opens the pause menu. **RESUME** (or pressing
Start again) returns to gameplay. When using the pre-rendered soundtrack, music
continues playing softly in the background.

### Saving

**SAVE AND QUIT** records your progress and exits to the title screen;
**CONTINUE** on the mode menu then picks up where you left off.

Saves are checkpoint-based rather than mid-frame emulator states: continuing
restarts from the beginning of the wave you paused in, and selecting
**CONTINUE** consumes the save file.

**FORFEIT** prompts `"ARE YOU SURE PLAYER N?"` with the cursor defaulting to
NO. Choosing YES strips that player's remaining continues and lives, ending
their run immediately. In a 2-player game, each player is prompted separately so
one player can drop out while the other continues. In 1 PLAYER AI ASSIST, Player
1 decides for both themselves and the AI.

## Video settings

Open **OPTIONS > VIDEO**:

- **VSYNC:** `AUTO` maintains the game's native timing on any monitor without
  tearing and is recommended for almost all setups. `VSYNC`, `VSYNC HALF`, and
  `VSYNC THIRD` lock game speed to every 1, 2, or 3 display refreshes; the menu
  shows your monitor's refresh rate and resulting speed.
- **PICTURE:** `ORIGINAL 4:3`, or `WIDESCREEN 16:9` for a
  [wider view of the street](#widescreen-mode-48).
- **DISPLAY:** `WINDOW` or `FULLSCREEN`.
- **INTEGER SCALING:** Scales strictly by whole multiples for uniform pixel
  sizes with letterboxing/pillarboxing. Enabled by default on Windows, Linux,
  and PS5; disabled on macOS.
- **SCALING FILTER:** Controls how the image is resized. `NEAREST` stays razor
  sharp, though non-integer scales create uneven pixel widths; `BILINEAR`
  softens and blurs edges; `HYBRID` sharp-scales up to the next integer
  multiple and then bilinear-scales down to fit the window, keeping pixels both
  crisp and even; `METALFX` (macOS 13+) uses Apple's MetalFX spatial upscaler.
  Defaults to `HYBRID` on macOS and `NEAREST` elsewhere. On macOS, the game
  renders at native display pixel resolution.
- **FRAME GENERATION** (macOS 26+ on supported Apple GPUs; hidden elsewhere):
  Uses MetalFX frame interpolation to synthesize an intermediate frame between
  every two game frames. Because the game updates its picture at 30 fps during
  gameplay, output is smoothed to 60 fps (even on 120 Hz displays), adding roughly
  17 ms of latency. Available only with VSYNC set to `AUTO` and without
  `--turbo`. `ON` lets MetalFX blend sprites changing pose between frames;
  `ON, NO POSE BLEND` holds the previous pose while moving it halfway, switching
  to the new pose on the real frame. Defaults to `OFF`.
- **RESET TO DEFAULTS:** Restores default values in the UI (not applied until
  you select SAVE AND APPLY).
- **SAVE AND APPLY:** Applies changes immediately and persists them to
  `video.yaml`.
- **CANCEL:** Discards unsaved changes and exits (same as Start or Esc).

Command-line flags override `video.yaml` for the current session. The menu
still displays those overridden values and lets you adjust them, and SAVE AND
APPLY writes whatever is currently shown on screen.

## Quality-of-life settings

Because these options alter the original game's rules or presentation, all of
them start disabled. Open **OPTIONS > QUALITY-OF-LIFE**, which spans two pages
(press Left/Right on the PAGE row to switch). The short names in parentheses
enable each option from the command line:

**Page 1**

- **ROLL CAMERA EARLIER** (`cam`): Starts scrolling the camera once the player
  reaches 30% of the screen width instead of 55% (70% instead of 45% on Round 8,
  which scrolls left), giving you much better visibility ahead.
- **FRIEND GRAB KEEPS WEAPON** (`grab`): Being grabbed by a teammate no longer
  forces you to drop your weapon—it is hidden during the hold and restored when
  released. Enemy grabs and any damage hits (including friendly throws) still
  knock weapons away.
- **ENEMY DAMAGE CIRCLES** (`damage`): Displays a translucent ring above any
  damaged regular enemy, with an inner disc that grows as health drops and fills
  the ring upon defeat. Color indicates enemy family: Garcia (blue), Nora (red),
  Signal (yellow), Haku-Ro (purple), Jack (dark grey). Bosses keep their
  original health bar.
- **CHEAT ENABLED** (`cheat`): Exposes the extra lives and stage-select rows in
  OPTIONS without needing the original hidden P2 chord. Turning it on from the
  menu prompts for `Special+Punch+Jump+Right` (press Start—or OPTIONS on PS5—to
  cancel). Chosen values last until the game closes.

**Page 2**

- **SAVE HIGH SCORES** (`scores`): Persists the high-score table across runs in
  `highscores.yaml`. Selecting SAVE AND APPLY with this disabled deletes the
  file.
- **PLAYER 1 INITIALS** and **PLAYER 2 INITIALS**: Configured via an on-screen
  keyboard. When set, qualifying for a high score skips manual name entry and
  jumps straight to the continue prompt; when unset, the original entry screen
  appears. Under 1 PLAYER AI ASSIST, the AI's initials are always `AI`.

SAVE AND APPLY writes all settings to `qol.yaml`. Passing `--qol cam,grab`
enables those flags for a single session on top of the file; as with video
settings, the menu reflects them and SAVE AND APPLY saves what is shown.

## Widescreen (Mode 48)

Enabling `WIDESCREEN 16:9` in [Video settings](#video-settings) (or passing
`--widescreen`) switches the VDP from Mode 40 (320×224) to **Mode 48**, a
custom VDP mode that never existed on original hardware. The output frame
becomes 48×27 tiles (384×216, 16:9). Core game logic stays intact, while the
expanded viewport reveals extra columns from the planes and sprite table:

- Layers A and B and sprites each reveal 4 additional tiles per side (sprites
  visible from X 96 to 480), keeping every sprite aligned with its background;
- The window plane retains its 40 columns, centered on screen;
- The top tile row of every layer is cropped from display;
- The gameplay HUD drops its yellow border and gray background plate and shifts
  down one tile to clear that cropped top row.

Remote-access framebuffer snapshots and debug PNGs also capture at 384×216. See
the [widescreen log book](WidescreenLogBook.md) for the full technical record.

## Pre-rendered soundtrack

By default, `sor` plays audio pre-rendered from your ROM via
[Genesis Plus GX](https://github.com/ekeeke/genesis-plus-gx) using the Nuked
OPN2 core (YM3438, no low-pass filter, 48 kHz lossless FLAC): every music track
with its authentic console loop point, every sound effect, and every PCM voice
clip. Real-time host chip emulation sounds noticeably worse for the reasons
explained in the
[Developer Journey](DeveloperJourney.md#where-faithful-was-not-enough).

`scripts/render_soundtrack.py`—the final step of the
[platform build guide](BuildingDesktop.md#step-4-build-and-run)—takes around
four minutes and writes ~265 MB into `StreetsOfRageRecompilation/rom/soundtrack/`
beside your ROM. Because those files are derived from the copyrighted ROM, they
remain local and are never tracked in Git.

### What sounds different

The game's own 68000 sound driver continues running normally while only the chip
output is swapped, so track starts, fades, the pause jingle, and stop commands
all trigger on the exact same frames as real hardware. Each music track is split
into two stems that sum cleanly to the full mix, matching how the game fades
audio: drums (DAC) and PSG cut immediately while FM fades out over 1.3 seconds.

One behavioral improvement is intentional: on real hardware, sound effects borrow
a music channel while playing; with pre-rendered audio, the music plays through
uninterrupted. Under `--turbo`, the soundtrack keeps playing at normal speed.

### Choosing another soundtrack

A soundtrack directory consists of the FLAC stems plus their `manifest.tsv`.
To render a second set using the Model 1 YM2612 chip:

```bash
./scripts/render_soundtrack.py --chip ym2612 --out ~/sor-audio
```

Then point `sor` at that directory, or disable pre-rendered audio altogether to
use real-time emulation:

```bash
./scripts/run.py --soundtrack ~/sor-audio
```

```bash
./scripts/run.py --sound emulated
```

In the launcher GUI, these correspond to the **Sound** and **Soundtrack
folder** fields in the host panel (leaving the folder blank defaults to beside
the ROM).

If no soundtrack is found, `sor` logs a warning and falls back to real-time chip
emulation. On PS5, there is no fallback—the soundtrack is required.

## Keyboard shortcuts

| Shortcut | Available       | Effect                                                                                                            |
| -------- | --------------- | ----------------------------------------------------------------------------------------------------------------- |
| `Ctrl+F` | Always          | Toggle between windowed and fullscreen mode for the current session                                               |
| `Ctrl+Q` | Always          | Quit cleanly                                                                                                      |
| `Ctrl+R` | `--debug-utils` | Cold-restart the game while preserving the process and remote TCP connection                                      |
| `Ctrl+P` | `--debug-utils` | Save the composited frame as `screenshot_NNN.png`                                                                 |
| `Ctrl+S` | `--debug-utils` | Save a full VDP diagnostic sheet as `vdp_NNN.png` (frame, tile sheets, nametables, and registers)                 |

All captures are saved to the current working directory.

## Debug cheats

These shortcuts are analysis/debugging aids rather than gameplay features, and
are active only with `--debug-utils`. Hold **Alt** (Windows/Linux) or
**Option** (macOS) and press the key (keyboard only):

| Key     | Effect                                                                                                                                      |
| ------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| `L`     | Grant Player 1 one extra life (up to `0xFF`)                                                                                                |
| `S`     | Grant Player 1 one extra special attack (up to `0xFF`)                                                                                      |
| `P`     | Toggle Player 1 punch damage ×12 (capped at the cartridge's maximum damage nibble)                                                          |
| `K`     | Defeat all active enemies (including bosses) via their normal lethal state transitions                                                      |
| `W`     | Trigger the police special for the active player without spending a special stock                                                           |
| `1`–`8` | Jump straight to that stage's intro                                                                                                         |
| `G`     | Defeat every **Garcia** (types `$20`–`$23`)                                                                                                 |
| `N`     | Defeat every **Haku-Ro** ninja (types `$25`, `$2A`)                                                                                         |
| `B`     | Defeat every **Signal** (type `$24`)                                                                                                        |
| `J`     | Defeat every **Jack** (type `$27`)                                                                                                          |
| `U`     | Defeat every **Nora** (type `$26`)                                                                                                          |
| `X`     | Round 8: defeat every enemy and boss leading up to **Mr. X**; once his throne-room scene starts (types `$33`–`$35`), leaves him and his Garcias to fight |

The family-specific sweeps use the same forced-death path as `K`, so scoring,
HUD updates, and cleanup run normally. They target regular enemies only (bosses
use distinct lethal sequences, making `X` the one exception). Hotkeys use each
enemy's initial where available: Signal uses `B` and Nora uses `U`, since `S`
grants a special attack and `N` clears the ninja.

## Startup flags

`sor --help` displays these flags in the same categories, and `--version`
prints the build version. On Windows, `sor` opens a console window only when
passed `--debug-utils`, `--debug-log`, `--call-log`, `--aux-addr-file`,
`--help`, or `--version`.

### Game

| Flag            | Meaning                                                                                                |
| --------------- | ------------------------------------------------------------------------------------------------------ |
| `--rom PATH`    | Path to the ROM image. Default: `rom/SOR.bin`                                                          |
| `--lang jp\|en` | Console region/language: `jp` (Japanese) or `en` (overseas). Default: `en`                             |
| `--hz 50\|60`   | Console video standard: `60` (NTSC) or `50` (PAL). Default: `60`                                       |
| `--qol A,B`     | Enable [quality-of-life options](#quality-of-life-settings) for this run: `cam`, `grab`, `damage`, `scores`, `cheat` |
| `--default-qol` | Ignore `qol.yaml` for this run while keeping anything specified by `--qol`. Ideal for scripts and benchmarks |

### Video

| Flag                                                | Meaning                                                                                                     |
| --------------------------------------------------- | ----------------------------------------------------------------------------------------------------------- |
| `--fullscreen`, `--windowed`                        | Launch in fullscreen or windowed mode. Default: value from `video.yaml`                                     |
| `--widescreen`, `--no-widescreen`                   | Enable or disable [Mode 48](#widescreen-mode-48) widescreen output                                          |
| `--integer-scaling`, `--no-integer-scaling`         | Scale strictly by integer multiples, centered with borders (e.g., 320×224 on 1920×1080 renders at 4× = 1280×896) |
| `--scaling-filter nearest\|bilinear\|hybrid\|metalfx` | Select the scaling filter (see SCALING FILTER in [Video settings](#video-settings)). `metalfx` requires macOS 13+ (falls back to `hybrid` elsewhere). Default: `video.yaml`, or `hybrid` on macOS / `nearest` elsewhere |
| `--frame-generation off\|on\|no-pose-blend`        | Configure MetalFX frame generation (see FRAME GENERATION in [Video settings](#video-settings)). Requires macOS 26+. Default: `video.yaml`, or `off` |
| `--frame-sync auto\|vsync\|vsync-half\|vsync-third` | Choose the frame-pacing clock. `auto` (default) uses an internal timer for accurate speed and tear-free output on any monitor (including VRR in fullscreen). Other modes lock to every 1, 2, or 3 display refreshes |
| `--default-video`                                   | Ignore `video.yaml` for this run while keeping explicit video flags. Ideal for scripts and benchmarks       |

### Audio

| Flag                            | Meaning                                                                                                                                        |
| ------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| `--silent`                      | Mute all audio output, including the soundtrack                                                                                                |
| `--sound prerendered\|emulated` | `prerendered` (default) plays the [FLAC soundtrack](#pre-rendered-soundtrack), falling back to `emulated` if missing; `emulated` runs YM2612, PSG, and Z80 DAC in real time |
| `--soundtrack DIR`              | Custom soundtrack directory. Default: `soundtrack/` beside the ROM                                                                             |

### AI

| Flag            | Meaning                                                                                                                                  |
| --------------- | ---------------------------------------------------------------------------------------------------------------------------------------- |
| `--ai-path DIR` | Directory containing the AI package (`sor_ai`). Default: `ai-code` in the working directory; `scripts/run.py` passes the repository copy |
| `--ai-assist`   | Let the AI control Player 2 from launch regardless of the selected menu mode                                                             |

### Development

| Flag                   | Meaning                                                                                                                                                        |
| ---------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `--debug-utils`        | Enable debug [shortcuts](#keyboard-shortcuts), [cheats](#debug-cheats), and the remote TCP server                                                              |
| `--port PORT`          | Remote-access TCP port when `--debug-utils` is active. Default: `6969` (`0` disables it)                                                                       |
| `--turbo N`            | Run simulation at `60 × N` Hz using the internal timer unless overridden by `--frame-sync`                                                                     |
| `--debug-log`          | Log CPU and VDP state once per second                                                                                                                          |
| `--call-log PATH`      | Record every 68000 subroutine entry and call to a [CSV log](Researching.md#who-calls-whom-the-call-map), overwriting any existing file                         |
| `--aux-addr-file PATH` | [Discovery mode](Researching.md#finding-missing-code): append any unknown indirect-dispatch address to `PATH` and exit with status `42` instead of aborting    |
| `--console-menus`      | Preview the PS5-specific menu layout on desktop for testing                                                                                                    |
