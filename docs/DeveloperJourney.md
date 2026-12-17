# Developer Journey and Project Structure

[Back to the README](../README.md)

<p align="center">
 <img src="firstlevel.webp" width="400">
</p>

*Streets of Rage* fits on a 512 KiB Mega Drive cartridge. This document tells the
story of how it became a native C++23 program running on Windows, macOS, Linux,
and PlayStation 5—complete with a lossless render of its soundtrack and an AI
that can play alongside you—and explains how each piece of the architecture fits
together.

- [The project at a glance](#the-project-at-a-glance)
- [Reading the game](#reading-the-game)
- [From 68000 code to C++: `RageDecompiler`](#from-68000-code-to-c-ragedecompiler)
- [A console for the C++ to run on: `MegaDriveEnvironment`](#a-console-for-the-c-to-run-on-megadriveenvironment)
- [Replacing generated code by hand](#replacing-generated-code-by-hand)
- [Where faithful was not enough](#where-faithful-was-not-enough)
- [An AI that plays by the rules: `autoplay`](#an-ai-that-plays-by-the-rules-autoplay)
- [Getting it to players](#getting-it-to-players)
- [Where it is going](#where-it-is-going)
- [Acknowledgments](#acknowledgments)

## The project at a glance

![Animated diagram of the development process, from the ROM to the PS5 port and the roadmap](developer-journey.svg)

| Directory                                                               | What it holds                                                                                     |
| ----------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------- |
| [`RageDecompiler/`](../RageDecompiler/)                                 | Python tools for disassembly, C++ recompilation, label generation, and runtime code discovery     |
| [`MegaDriveEnvironment/`](../MegaDriveEnvironment/)                     | The SDL3-based Mega Drive host runtime, also usable as a standalone library for new games         |
| [`StreetsOfRageRecompilation/`](../StreetsOfRageRecompilation/)         | The game itself: generated and hand-written C++, analysis data, the `sor` binary, and PS5 port    |
| [`autoplay/`](../autoplay/)                                             | The symbolic AI and the live Python observer that monitors a running `sor` instance               |
| [`StreetsOfRageBuilder/`](../StreetsOfRageBuilder/)                     | The guided desktop & PS5 installer: installs tools, clones source, verifies ROM, builds shortcuts |
| [`MegaDriveEnvironmentSampleGame/`](../MegaDriveEnvironmentSampleGame/) | A small sample game targeting both the PC host runtime and real Mega Drive hardware               |

`MegaDriveEnvironment`, `RageDecompiler`, and `StreetsOfRageRecompilation` must
remain sibling directories, which matches the layout of this meta-repository.

## Reading the game

The reverse-engineering work builds on two foundational community projects:
[gsaurus's annotated disassembly](https://github.com/gsaurus/sor-disassemblies/)
provided the initial foothold into the ROM, and
[Genesis Plus GX](https://github.com/ekeeke/genesis-plus-gx) served as a de
facto hardware reference for the console.

Everything discovered beyond those foundations lives in
`StreetsOfRageRecompilation`, organized into three directories:

- **`code-analysis/`** holds the ground-truth metadata that drives both
  recompilation and analysis: symbol labels, auxiliary entry-point addresses, and
  the list of subroutines rewritten by hand.
- **`output/`** contains the full program disassembly (`sor.asm` and `sor.map`),
  formatted for human inspection and structured so language models can study the
  game's behavior and control flow. Because it is derived from the ROM, Git
  ignores it; `./scripts/disassemble_to_asm.py` regenerates it locally.
- **`ai-analysis/`** holds detailed technical write-ups covering every major
  subsystem—from the graphics engine and scrolling to each boss's state
  machine—authored in collaboration with several frontier language models.

See [Researching](Researching.md) for how to navigate and build on this data.

## From 68000 code to C++: `RageDecompiler`

`RageDecompiler` disassembles the ROM and transpiles the routines the game
actually executes into C++. It is deliberately selective: the cartridge contains
unreachable dead code, and the goal was never to blindly translate all 512 KiB
of ROM, only the live program. The real challenge is locating that live code when
patterns like jump tables and function-pointer tables obscure static control flow.

The recompiler begins with what it can prove statically: everything reachable
from the entry point at `0x200`, the interrupt autovectors, and all direct calls
radiating from them. Routines reached only through indirect jumps or calls are
invisible to that static walk, so it also reads
`StreetsOfRageRecompilation/code-analysis/aux_addresses.txt` for additional
known entry points. The compiled executable closes that feedback loop: running
`sor --aux-addr-file FILE` appends any unmapped indirect-dispatch target to
`FILE` and exits cleanly with status `42`.

Early on, I assumed playing through the game would surface a handful of missing
entry points that would quickly lead to the rest. In practice, the 68000
control flow proved far more tangled, with shared subroutines entered from many
scattered call sites. That led to **speculative discovery mode**: the recompiler
scans the ROM for anything that looks like valid 68000 code, compiles it
speculatively, and instruments every entry. Playing the game then confirms which
speculative targets are genuinely reached at runtime—logging dozens or hundreds
of verified addresses in a single run without restarting. Only confirmed
addresses make it into `aux_addresses.txt`, keeping dead code out of the final
build.

Discovery became a tight iterative loop:

**exercise the game** → **record reached addresses** → **recompile** → **play again**

## A console for the C++ to run on: `MegaDriveEnvironment`

Transpiled 68000 code still expects to talk to Mega Drive video, audio, and
input registers, so that hardware environment has to exist on the host.
`MegaDriveEnvironment` provides it: an emulated VDP (Video Display Processor),
sound chips, controllers, and memory-mapped I/O wired to the operating system
through SDL3.

This abstraction made it possible to boot and play the recompiled game long
before its rendering, audio, or hardware-facing routines were rewritten by hand.
It is also useful on its own: developers can build new Mega Drive games as native
PC applications targeting the emulated VDP instead of Vulkan or DirectX, while
sharing 90%–100% of the same code with a real cartridge ROM.
[`MegaDriveEnvironmentSampleGame`](../MegaDriveEnvironmentSampleGame/)
demonstrates this dual-target workflow, complete with a resource-packaging setup
for tiles, audio samples, and Z80 programs.

## Replacing generated code by hand

Auto-generated C++ runs accurately, but it reads like literal translated 68000
opcodes. Over a hundred key subroutines have since been rewritten into clean,
readable C++ with LLM assistance and listed in
`code-analysis/manual_functions.txt`. These range from asset decompression and
VBlank wait loops (replacing hardware busy-waits with proper host waits) to
input handling, menus, sound commands, and object and boss AI routines.

One architectural rule governs every manual rewrite: **rewritten code never
moves the game's state**. Every variable and struct field stays inside the
emulated Mega Drive work RAM at its original address, width, and encoding, and
is updated on the exact same frame as the original ROM. That invariant keeps
gameplay faithful and guarantees compatibility with the AI, which observes the
game strictly by reading RAM addresses. Move a field into a native C++ object,
and the AI goes blind to it.

The ROM image itself also remains untouched—modifying it breaks the cartridge's
boot checksum and halts execution.

## Where faithful was not enough

In several areas, literal hardware emulation fell short of a great modern
experience, and each required a deliberate engineering trade-off:

**Sound.** *Streets of Rage* runs its music driver on the 68000 and spends a
considerable fraction of each frame performing bus handshakes with the Z80. Those
synchronizations are free on real silicon, but expensive to emulate accurately on
a host CPU, leaving real-time sound emulation noticeably degraded. Instead, a
[custom renderer built on Genesis Plus GX](Playing.md#pre-rendered-soundtrack)
records every track, sound effect, and voice sample through the ROM's own sound
engine into lossless FLAC files. At runtime, `sor` plays those stems on the
exact frames the game triggers them. Each music track is split into two stems
because the game's fade-out treats them differently: FM channels fade smoothly,
while drums (DAC) and PSG stop immediately.

**Input.** Rather than emulating raw Mega Drive controller ports directly, `sor`
reads keyboards and gamepads via SDL3 and maps them to logical gameplay actions.
That separation is what enables the [six-button scheme](Playing.md#controls) and
per-player custom bindings.

**Timing.** Modern displays rarely run at the Mega Drive's exact ~60 Hz cadence.
With `--frame-sync auto`, an internal high-precision timer drives game ticks
while frames are presented via vsync without blocking the simulation—delivering
accurate speed and tear-free output on any monitor (including VRR displays) with
zero per-monitor configuration.

**Widescreen.** [Mode 48](Playing.md#widescreen-mode-48) introduces a 16:9 VDP
mode that never existed on real hardware. Early prototypes expanded the visible
columns while centering only sprites, which shifted sprites 32 pixels out of
alignment with the background—shop shutters floated away from their doorways,
and falling into a pit in Round 4 happened 32 pixels away from the pit itself.
Centering every plane fixed the alignment, and the full engineering story is
documented in the [widescreen log book](WidescreenLogBook.md).

**Quality of life.** Options like earlier camera scrolling and keeping your
weapon on teammate grabs alter original gameplay balance, so all of them remain
off by default.

## An AI that plays by the rules: `autoplay`

![AI autoplay in action](ai_auto.webp)

`autoplay` began as a diagnostic window into the running game. It connects to
`sor` over TCP via the `megadrive_remote` library in `MegaDriveEnvironment`,
rendering a live HUD with game mode, stage, wave, timer, player stats, and a 2D
map of every active and off-screen actor.

Once the game's internals were thoroughly mapped out, building an AI to play it
was the natural next step. The AI is **100% symbolic**—no neural networks, no
reinforcement learning. It anticipates enemy attacks because reverse-engineering
uncovered the exact routines controlling each enemy. It obeys one strict rule:
it may read RAM freely, **but never write it**. Every move goes through virtual
controller inputs, subject to the same control scheme a human player uses.

### How it decides

Each tick runs a six-stage decision pipeline built around *tokens*:

1. **Observe:** Convert the RAM snapshot into structured `Information` tokens
   representing both players, typed enemy and boss classes, weapons, food, and
   stage hazards.
2. **Infer:** Derive higher-level tactical facts that require computation, such
   as whether the player is surrounded.
3. **Propose:** Generate every viable `Verb` for the current state—walk, punch,
   jump-kick, grab and suplex, throw a knife, dodge a projectile, break a
   container, advance the stage, or call the police.
4. **Filter:** Discard any verb that could harm the other player, whether human
   or AI.
5. **Rank:** Score each candidate's urgency and pick the winner. The live HUD
   displays both the chosen verb and the alternatives it outranked.
6. **Execute:** Hand the winning verb to a small, non-blocking state machine
   that outputs that tick's button presses.

### Why general rules were not enough

On general heuristics alone, the AI leaned too heavily on calling the police and
frequently walked into attacks it could have anticipated. The solution was to
give tougher opponents **ROM models**: Python mirrors of their actual 68000
state machines, frame timings, and hitboxes, which the AI simulates forward to
evaluate its next move. Street enemies (Garcia, Signal, Haku-Ro, and Nora)
share a common lookahead model, while Jack and every boss (Antonio, Souther,
Abadede, Bongo, Onihime & Yasha, and Mr. X) each have a dedicated model and
fight plan. Navigation is handled by a rectangle pathfinder that routes around
walls, pits, props, and Round 6's drop press.

Reading the assembly revealed quirks that playtesting alone would rarely
uncover: Souther can never break out of a player hold, and releasing him leaves
him positioned for an immediate re-grab; Abadede's charge never re-aims mid-run,
so stepping in from 17 or 18 lanes away walks him straight into a hold; and Bongo
has no contact hitbox at all—only his flame hurts.

### Measured, not assumed

No AI behavior change ships without empirical verification against the live
game—and one entire session of changes that regressed performance was reverted
in full. The benchmarks below were measured with both food pickups and police
specials disabled, since a strategy that only survives by healing is not a real
strategy:

| Opponent               | Before                       | After                                      |
| ---------------------- | ---------------------------- | ------------------------------------------ |
| Antonio                | 3.25 hits, 13–32 s           | 0 hits (Blaze, Axel), 0.2 (Adam), 2.2–9 s  |
| Souther                | 2.15 hits, 17–27 s           | 0 hits in 16 fights (Blaze), 2–4 s         |
| Abadede                | 7 hits, 31 s                 | 0 hits across all three characters, 2.4–5.6 s |
| Bongo                  | 7 hits, 2 lives              | 0 flame hits across all three, 3.3–4.4 s   |
| Souther pair           | 7.6 hits, 3 of 9 games lost  | 1.75 hits, 0 of 12 games lost              |
| Street enemies (10 runs) | 131 hits                   | 70 hits                                    |

Measuring systematically uncovered surprises of its own:

- Identical code can swing anywhere from 0 to 12 hits on a single run, so
  performance is always evaluated across multi-run batches rather than individual
  fights.
- Four apparent "losses" turned out not to be AI failures at all—the console had
  reset because a debug sweep accidentally wrote a death state into an enemy
  slot that was still spawning.
- The AI's physics projection originally ran at twice the game's real speed
  because the game updates objects at 30 Hz. Fixing that bug actually made
  results *worse* (65 hits vs. 47 across 16 Antonio fights) because the fight
  plans had been tuned around the old projection. The fix was reverted: measured
  performance beat theoretical accuracy.

Dedicated helper scripts drop the AI directly in front of any round's boss
(`scripts/play.py --preset boss --level N`) or run full stages in turbo mode,
and recorded stalls can be replayed offline through the exact same pipeline.

### 1 PLAYER AI ASSIST

Beyond running as an external observer script, the AI is embedded directly into
the game as its own mode: a two-player campaign with the AI controlling Player
2. `sor` embeds a private CPython runtime (independent of any system Python) and
runs the exact same `autoplay/ai-code` package—or a custom folder via
`sor --ai-path DIR`. The external `autoplay` window can still attach alongside
it, leaving Player 1 open for external control while the embedded AI keeps Player 2.

For deeper details, see [`autoplay/AI.md`](../autoplay/AI.md) for the
architecture, [`autoplay/README.md`](../autoplay/README.md) for usage and
options, and [`autoplay/CLAUDE.md`](../autoplay/CLAUDE.md) for ROM models,
benchmarks, and testing workflows.

## Getting it to players

Building C++ from source requires a compiler, several libraries, and a bit of
patience. To make the project accessible to non-developers,
[Streets of Rage Builder](BuildingDesktop.md#using-the-builder-recommended) wraps
the entire setup—from installing build tools to creating desktop shortcuts—into
a guided installer.

The [PlayStation 5 port](BuildingPS5.md) pushes the project even further from
the original hardware: a native homebrew title rendered through Mesa's RADV
Vulkan driver, complete with a statically linked CPython runtime. Its entire
cross-compilation toolchain lives inside a container image, so anyone with a
container engine can build it.

## Where it is going

1. **Reimplement every game subroutine in C++.**
2. **Make the C++ codebase idiomatic and readable**, replacing translated
   opcodes with named routines, fields, and constants while preserving the
   original gameplay rules and work-RAM layout.
3. **Remove the remaining emulated hardware dependencies**, implementing
   graphics directly through SDL just as audio and input already are—replacing
   the emulated chips while keeping the work-RAM layout intact.
4. **Unlock higher-level enhancements**, such as high-resolution replacement
   assets and variable-refresh-rate frame interpolation, while advancing core
   game logic at its authentic frame rate.

## Acknowledgments

I would like to thank [ekeeke for Genesis Plus GX](https://github.com/ekeeke/genesis-plus-gx),
which served as a de facto technical reference for the SEGA Mega Drive, and
[gsaurus for the Streets of Rage disassembly](https://github.com/gsaurus/sor-disassemblies/)
and annotations, which provided an invaluable starting point for analyzing the
game. And of course, a huge thank-you to my AI coding partners—Claude, ChatGPT,
and Grok 4.5—without whom pulling off a side project of this scale would have
been impossible!
