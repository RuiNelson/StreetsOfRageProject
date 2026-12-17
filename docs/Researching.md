# Researching

[Back to the README](../README.md)

This project was built to open up *Streets of Rage*'s internals for study. This
guide explains how to inspect the disassembled game, trace runtime call flows,
observe live memory, and expand what has been discovered. For the story behind
these tools, see [Developer Journey and Project Structure](DeveloperJourney.md).

Everything below requires [a manual build](BuildingDesktop.md#building-by-hand)
and your own ROM. Unless a command begins with `cd`, run it from the root of
the repository.

- [Reading the code](#reading-the-code)
- [Who calls whom: the call map](#who-calls-whom-the-call-map)
- [Observing the running game](#observing-the-running-game)
- [Finding missing code](#finding-missing-code)
- [Keeping the analysis in step](#keeping-the-analysis-in-step)

## Reading the code

Start by generating the full-program assembly, which writes `sor.asm` and
`sor.map` into `StreetsOfRageRecompilation/output/` (ignored by Git since they
are derived from the ROM):

```bash
./scripts/disassemble_to_asm.py
```

Three directories inside `StreetsOfRageRecompilation/` complement the listing:

- **[`ai-analysis/`](../StreetsOfRageRecompilation/ai-analysis/)** contains
  per-subsystem technical manuscripts covering graphics, scrolling, compression,
  sound, controls, levels, combat, items, the campaign, and
  [every enemy and boss](../StreetsOfRageRecompilation/ai-analysis/enemy-ai.md).
- **`code-analysis/`** is the single source of truth for symbol names and
  locations (`labels.csv`, `addresses.csv`), as well as the list of subroutines
  rewritten by hand (`manual_functions.txt`).
- **`generated/`** holds the transpiled C++ version of the same program, handy
  for cross-referencing—though you should always treat the assembly as the
  primary source of truth.

To see the remaining analysis and helper tools:

```bash
cd StreetsOfRageRecompilation && PYTHONPATH=../RageDecompiler python3 -m tools --help
```

## Who calls whom: the call map

Static assembly shows what *could* be called; a runtime call log shows what
*actually* ran. Launch the game with call logging enabled and play through the
scenario you want to inspect:

```bash
./scripts/run.py --call-log calls.csv
```

Then aggregate the raw CSV log into a deduplicated SQLite database:

```bash
cd StreetsOfRageRecompilation && python3 tools/call_map.py ../calls.csv --database call-map.sqlite
```

### Asking it questions

From `StreetsOfRageRecompilation/`, this query lists every caller of `$019D16`
along with its call site and call count:

```bash
sqlite3 -header -column call-map.sqlite "SELECT source_name, callsite_address, observed_count FROM callsite_flow WHERE target_address = '\$019D16' ORDER BY observed_count DESC;"
```

And this query finds labelled subroutines that were never entered during the
recorded session:

```bash
sqlite3 -header -column call-map.sqlite 'SELECT address, name FROM subroutine_activity WHERE entry_count = 0;'
```

Three SQLite views provide human-readable summaries:

| View                  | One row per                                                                        |
| --------------------- | ---------------------------------------------------------------------------------- |
| `subroutine_activity` | Subroutine: total entries and counts of distinct callers and callees               |
| `subroutine_flow`     | Observed caller-to-callee edge, with total call count                              |
| `callsite_flow`       | Observed caller, specific call site, and callee, with total call count             |

Their underlying tables are `subroutine_entry`, `callsite`, `call_edge`, and
`callsite_target`. The database retains every routine from `labels.csv`,
including unexecuted ones. Keep in mind that call counts reflect only what was
observed in that session—an uncalled routine may still execute along another
branch or stage.

### Browsing it

Pass `--port` to launch an interactive web viewer right after building the
database:

```bash
cd StreetsOfRageRecompilation && python3 tools/call_map.py ../calls.csv --database call-map.sqlite --port 8080
```

Visit `http://127.0.0.1:8080` to search all known routines, distinguish observed
code from static labels, check call counts, and trace incoming and outgoing
call chains with exact call sites. By default the server binds only to
localhost unless you pass `--host`; `--labels` specifies a custom labels file.

### Log format

Call logs use the header `event,source,callsite,target`. A `call` row populates
all three address columns, while an `entry` row records only `source` (the
entered subroutine). Legacy three-column logs are still accepted for backward
compatibility.

Modern logs record the exact 68000 entry point even when multiple entry points
share one generated C++ function, and any `source` present in `labels.csv` is
preserved verbatim. For legacy logs, the tool infers anonymous grouped owners
from the nearest preceding label (`--trust-recorded-source` disables this).
Because old logs cannot reliably reconstruct non-contiguous entries, recompile
and capture a fresh log if an expected subroutine appears missing.

## Observing the running game

Passing `--debug-utils` opens a local TCP interface that lets external scripts
inspect live RAM, VDP state, and framebuffers. For example, this Python snippet
prints the frame counter and the word that turns nonzero during a pause or
police special:

```python
from megadrive_remote import MegaDriveClient

with MegaDriveClient("127.0.0.1", 6969) as game:
    print(game.get_game_uptime_frames())
    print(game.read_value(0xFFFA1A, width=2))
```

Start the game in one terminal, then run your script in another with
`PYTHONPATH=MegaDriveEnvironment/python/src python3 your_script.py`:

```bash
./scripts/run.py --debug-utils
```

See the [client README](../MegaDriveEnvironment/python/README.md) for the full
API. For a ready-made visual debugger, launch the `autoplay` observer—which
renders a live HUD and 2D actor map as described in
[`autoplay/README.md`](../autoplay/README.md):

```bash
./scripts/autoplay.py
```

A few built-in shortcuts also make it fast to reach the exact moment you want to
investigate:

- `Alt`/`Option` + `1`–`8` [warps directly to any stage](Playing.md#debug-cheats),
  alongside hotkeys for clearing enemies or adding lives.
- `Ctrl+S` [captures a full VDP diagnostic image](Playing.md#keyboard-shortcuts)
  (frame, tile sheets, nametables, and registers), while `Ctrl+P` saves the
  frame alone.
- `./scripts/play.py --preset boss --level N` drops the AI straight into any
  stage's boss fight.

## Finding missing code

Static analysis cannot trace subroutines reached solely through jump tables or
other indirect dispatches, as explained in
[the Developer Journey](DeveloperJourney.md#from-68000-code-to-c-ragedecompiler).
Two helper scripts automate finding them and append confirmed targets to
`code-analysis/aux_addresses.txt` (keeping unreachable dead cartridge code out
of the recompiled output):

The conservative script rebuilds and runs the game once per newly discovered
address:

```bash
./scripts/discover_aux_conservative.py
```

The smart script pre-populates speculative code candidates first so a single
build can confirm dozens or hundreds of targets at once:

```bash
./scripts/discover_aux_smart.py
```

Unattended runs only discover paths they naturally traverse. Reaching an
unmapped target triggered by a specific gameplay situation will instead abort
during play and print the missing address to standard error:

```text
indirect dispatch to unknown address $XXXXXX (in fn $YYYYYY)
```

When this happens, inspect the dispatch instruction in `output/sor.asm`, decode
its jump table in the ROM, and add **all** targets from that table—not just
the single address that triggered—to `aux_addresses.txt`. Then regenerate the
C++, rebuild, and re-test the scenario.

## Keeping the analysis in step

Symbol names live in one place: `code-analysis/labels.csv` and
`addresses.csv` are authoritative, and the `ai-analysis/` manuscripts must stay
consistent with them. Whenever you add, rename, move, or delete a symbol, sync
and verify the manuscripts:

```bash
cd StreetsOfRageRecompilation && ./sync_ai_analysis.py && ./sync_ai_analysis.py --check
```

After changing any code label, regenerate the derived assembly and C++ files as
well—never rename symbols directly inside `output/sor.asm` or `generated/`:

```bash
./scripts/disassemble_to_asm.py
```

```bash
./scripts/generate_cpp_and_build.py
```
