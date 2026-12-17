# Streets of Rage Project

![macOS](https://img.shields.io/badge/macOS-Supported-000000?logo=apple)
![Windows](https://img.shields.io/badge/Windows-Supported-0078D4?logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCI%2BPHBhdGggZmlsbD0iI2ZmZiIgZD0iTTAgMGgxMS4ydjExLjJIMHpNMTIuOCAwSDI0djExLjJIMTIuOHpNMCAxMi44aDExLjJWMjRIMHpNMTIuOCAxMi44SDI0VjI0SDEyLjh6Ii8%2BPC9zdmc%2B)
![Linux](https://img.shields.io/badge/Linux-Supported-E95420?logo=linux&logoColor=white)
![PS5](https://img.shields.io/badge/PS5-Supported-003791?logo=playstation)

https://github.com/user-attachments/assets/84983bde-22ba-4627-94a7-a1f49b7dac3b

Welcome to my reverse-engineering and static recompilation project for SEGA's
celebrated Mega Drive classic (released as SEGA Genesis in North America),
*Streets of Rage*.

This is a strictly academic, non-commercial project. If you are looking for a
free copy of the game, you will not find one here: **this repository contains
no copyrighted game material**. The original ROM is deliberately omitted, so
you must supply a compatible image that you are legally entitled to use.

The project brings together a custom 68000-to-C++ recompiler, an SDL3 Mega Drive
host runtime, a cross-platform desktop and PS5 port, a lossless soundtrack
renderer, and a symbolic AI—all built to preserve *Streets of Rage* faithfully
while opening up its internals for study.

## Main features over the original (all optional)

- **1 Player AI Assist** — Play in 2-player mode with P1 under your control and
  P2 driven by a smart, human-like symbolic AI built specifically for this
  project. (And yes, you can still betray your AI partner at the end. ;))
- **Widescreen 16:9** — Expands both the rendered viewport and the active play
  arena to 16:9, updating the underlying camera, spawn, and enemy-visibility
  logic (such as enemies waiting just off-screen) to match.
- **6 action buttons** — The original game had to fit on a 3-button pad. This
  mode adds a dedicated button for the back attack (`B+C`, if you remember it),
  plus separate **Pick Item** and **Throw Knife** buttons—so you never grab an
  item when trying to punch an enemy, or throw a knife by mistake.
- **Checkpoint save support** — Proper checkpoint-based saving at wave gates
  rather than raw emulator save states, letting you save mid-run and continue
  later from the mode menu.

## Secondary features (all optional)

- **Enemy health display** — Subtle, translucent damage-circle indicators above
  regular enemies, color-coded by enemy family, so you can gauge remaining
  health without cluttering the screen.
- **Persistent high scores** — Saves the high-score table between runs, with
  preset player initials so you can skip manual name entry.
- **Early camera scroll** — Starts scrolling the camera sooner than the
  original midpoint trigger, giving you a clearer view of the street ahead.
- **Friend grab keeps weapon** — Prevents you from dropping your weapon when a
  teammate accidentally grabs you.
- **Menu-accessible cheats** — Unlocks the classic extra lives and stage-select
  options directly in the menu, without needing a second controller.
- **Pause menu** — Adds a proper pause screen with **Resume**, **Save and
  Quit**, and **Forfeit** options.
- **MetalFX Frame Generation (macOS only)** — Optional frame interpolation that
  smooths the game's 30 fps gameplay updates to 60 fps, including a mode that
  holds a sprite's previous pose on the interpolated frame instead of blending
  poses.

## Extra modes

Available under **EXTRA** on the mode menu:

- **Survival Mode** — 1 or 2 players. Pick any round (except the elevator) as a
  fixed-screen arena and fight endless waves of randomized enemies of every type
  and color in escalating numbers (up to 16 at once), with persistent top-3
  high scores.
- **GTA 6** — A lighthearted bonus mode: play through the campaign solo as the
  police car (need we say more?).

This project is open source—feedback, ideas, and contributions are always
welcome!

## Where to go next

- **I want to play it.** [Build it for Windows, macOS, or Linux](docs/BuildingDesktop.md),
  or [build it for PlayStation 5](docs/BuildingPS5.md). The guided Builder
  handles everything for you—just bring your own ROM.
- **I have it running.** [Playing](docs/Playing.md) covers controls, video and
  quality-of-life options, the pre-rendered soundtrack, the AI partner, and
  command-line flags.
- **I want to know how it was built.** The
  [Developer Journey and Project Structure](docs/DeveloperJourney.md) walks
  through the full story, from disassembling 68000 machine code to teaching a
  symbolic AI how to beat the game.
- **I want to study the game.** [Researching](docs/Researching.md) explains how
  to inspect the disassembly, generate runtime call maps, and observe live game
  state.
