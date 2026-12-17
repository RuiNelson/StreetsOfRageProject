# Building for PlayStation 5

[Back to the README](../README.md)

This target builds a standalone PlayStation 5 homebrew title with its own home
screen tile, rendered through
[Mesa's RADV Vulkan driver](https://github.com/mihawk-99/PS5_Vulkan). It runs
only on a jailbroken PS5 that you own and requires
[the same ROM as the desktop builds](BuildingDesktop.md#step-3-obtain-a-compatible-rom),
since no copyrighted game assets are distributed with the title.

## Before you start

**On the console:**

- [ShadowMountPlus](https://github.com/drakmor/ShadowMountPlus) 1.7beta4 or newer
- An FTP server if you want to transfer files over the network, such as
  [my ftpsrv fork](https://github.com/RuiNelson/ftpsrv-streamextract),
  [drakmor's ftpsrv](https://github.com/drakmor/ftpsrv), or
  [John Törnblom's ftpsrv](https://github.com/ps5-payload-dev/ftpsrv)

**On your computer:** roughly 12 GB of free disk space and a container engine—
[OrbStack](https://orbstack.dev/),
[Docker](https://www.docker.com/products/docker-desktop/), or
[Podman](https://podman-desktop.io/). The cross-compilation toolchain is built
inside a container image once (which takes a while), and subsequent builds
reuse it.

## Choose a route

| Route                             | Runs on                  | Additional requirements                                        |
| --------------------------------- | ------------------------ | -------------------------------------------------------------- |
| [The Builder](#using-the-builder) | Windows, macOS, Linux    | Git (which the Builder can install automatically)              |
| [The wizard](#using-the-wizard)   | Windows 11, macOS, Linux | Git, to clone the repository                                   |
| [By hand](#building-by-hand)      | macOS, Linux             | The [desktop build tools](BuildingDesktop.md#step-1-install-the-tools) |

## Using the Builder

![Streets of Rage Builder, choosing the PlayStation 5](ps5builder.webp)

Open [Streets of Rage Builder](BuildingDesktop.md#1-download-it) and select
**PlayStation 5 (Prospero)** in the first step. It verifies Git and your
container engine, downloads the source, validates your ROM, renders the
soundtrack, and compiles the title. **Send to PS5** then creates the
[ZIP packages](#installing-the-zip-files) or uploads everything over FTP, and
**Clean Up** offers to remove intermediate build artifacts once you are done.

## Using the wizard

A standalone terminal script automates the exact same workflow. On macOS and
Linux:

```bash
git clone --depth 1 --shallow-submodules --recurse-submodules https://github.com/RuiNelson/StreetsOfRageProject.git
```

```bash
cd StreetsOfRageProject
```

```bash
./scripts/ps5_wizzard.sh
```

On Windows 11, with [Docker Desktop](https://www.docker.com/products/docker-desktop/)
or [Podman Desktop](https://podman-desktop.io/):

```powershell
git clone --depth 1 --shallow-submodules --recurse-submodules https://github.com/RuiNelson/StreetsOfRageProject.git
```

```powershell
cd StreetsOfRageProject
```

```powershell
.\scripts\ps5_wizzard.cmd
```

The wizard verifies your ROM, renders the soundtrack, compiles the PS5 title,
and lets you either generate the [ZIP files](#installing-the-zip-files) in the
current directory or upload everything directly via FTP. At the end, it offers
to clean up the container image and build files while keeping your ROM and
rendered soundtrack for future reuse.

## Installing the ZIP files

Extract each archive onto the console, then verify
[the final console layout](#on-the-console-afterwards):

| File                             | Contains     | Extract into      |
| -------------------------------- | ------------ | ----------------- |
| `StreetsOfRage-PS5-homebrew.zip` | `PPSA99872/` | `/data/homebrew/` |
| `StreetsOfRage-PS5-data.zip`     | `sor/`       | `/data/`          |

## Building by hand

Use this workflow on macOS or Linux if you want to develop or debug the PS5 port
directly. C++ generation and soundtrack rendering run on your host machine, so
you need the [desktop tools](BuildingDesktop.md#step-1-install-the-tools) in
addition to a Docker-compatible container engine. On Windows, use the Builder or
the wizard instead: they normalize line endings on the build scripts after Git
checkout, whereas `build_ps5.py` expects LF endings.

[Clone the source](BuildingDesktop.md#step-2-get-the-source) and place your ROM
at `StreetsOfRageRecompilation/rom/SOR.bin`. Next, generate the C++ code:

```bash
./scripts/generate_cpp.py --speculative
```

Passing `--speculative` also compiles speculative entry points. While you play,
the PS5 build logs any newly reached entry points to `/data/sor/confirmed.txt`
without running a discovery loop or exiting.

Build the title into `StreetsOfRageRecompilation/dist-ps5/`:

```bash
./scripts/build_ps5.py
```

Render the soundtrack from your ROM (~4 minutes, ~265 MB)—on PS5, the
pre-rendered soundtrack is mandatory:

```bash
./scripts/render_soundtrack.py
```

Close the game if it is already running on your PS5, then deploy everything over
FTP (default port `2121`, override with `--port`):

```bash
./scripts/deploy_ps5.py --host your.ps5.address
```

## On the console, afterwards

The title tile appears on the PS5 home screen within a few seconds. The console
will contain:

| Folder                      | Contents                                                                                                                  |
| --------------------------- | ------------------------------------------------------------------------------------------------------------------------- |
| `/data/homebrew/PPSA99872/` | The homebrew application                                                                                                  |
| `/data/sor/`                | The ROM, `soundtrack/`, AI scripts in `ai-code/`, CPython in `python/`, `controls.yaml`, `video.yaml`, `qol.yaml`, and `ai.log` |

## Playing on the console

Everything in [Playing](Playing.md) applies on PS5 as well, with a few
console-specific differences:

- The PS5 pairs each controller with a signed-in console user, so a second human
  player requires a second user to be signed in. **1 PLAYER AI ASSIST** only
  needs one user.
- The game always runs fullscreen, and the menus omit the **BIND KEYBOARD** and
  **DISPLAY** rows.
- There is no command line on the console. To pass
  [startup flags](Playing.md#startup-flags), list them one per line in
  `/data/sor/args.txt`.

## If something goes wrong

- **A notification lists missing files and the game exits.** Either the ROM,
  `soundtrack/`, `ai-code/`, or `python/` is missing from `/data/sor/`. Unlike
  desktop builds, the PS5 version has no fallback—all four are required.
- **The AI does not move.** Check `/data/sor/ai.log` for the error details.

## Licensing

The compiled PS5 title links against GPL-3.0-licensed components of the PS5
graphics stack; see
[`prospero/LICENSING.md`](../StreetsOfRageRecompilation/prospero/LICENSING.md)
for details.
