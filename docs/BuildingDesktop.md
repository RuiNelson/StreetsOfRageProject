# Building for Windows, macOS and Linux

[Back to the README](../README.md)

![VDP Dump](vdp_dump.webp)

There are two ways to get the game running, and both require
[a ROM you are legally entitled to use](#step-3-obtain-a-compatible-rom):

- **[The Builder](#using-the-builder-recommended)** is a guided desktop app that
  handles every step for you. Use it unless you have a reason to build manually.
- **[Building by hand](#building-by-hand)** produces the exact same result from
  a terminal, and is the right choice if you want to modify the code or are on a
  platform the Builder does not target.

For the console port, see [Building for PlayStation 5](BuildingPS5.md).

## Using the Builder (recommended)

![Streets of Rage Builder](builder.webp)

**Streets of Rage Builder** supports Windows, macOS, and Debian-based Linux
distributions (Ubuntu and similar).

### 1. Download it

Download the installer for your operating system from the
[latest release](https://github.com/RuiNelson/StreetsOfRageProject/releases/latest):

| System                          | File                                             |
| ------------------------------- | ------------------------------------------------ |
| macOS (Apple Silicon and Intel) | `StreetsOfRageBuilder-X.Y.Z-macos-universal.dmg` |
| Windows (64-bit Intel/AMD)      | `StreetsOfRageBuilder-X.Y.Z-windows-x64.exe`     |
| Windows on ARM                  | `StreetsOfRageBuilder-X.Y.Z-windows-arm64.exe`   |
| Linux x64                       | `StreetsOfRageBuilder-X.Y.Z-x86_64.AppImage`     |
| Linux ARM64                     | `StreetsOfRageBuilder-X.Y.Z-aarch64.AppImage`    |

Because the installers are not yet code-signed, macOS, Windows, and your
browser will show a security warning on first launch. The release page explains
how to bypass the prompt safely.

### 2. Follow the steps

The steps are listed along the left side of the window; **Next** unlocks once
the active step finishes.

1. **Choose Target:** Select this computer. The alternative is
   [PlayStation 5](BuildingPS5.md#using-the-builder).
2. **Install Tools:** The Builder checks for Git, CMake, Ninja, Python (with
   Tk), and a C++ compiler, installing anything missing via WinGet, Homebrew, or
   `apt`. Installers run in a terminal window and may prompt for your password
   or administrator approval. The Builder re-checks automatically once they
   finish, or whenever you click **Re-check**.
3. **Download Source:** Pick an empty or new directory. The Builder clones the
   project version matching that Builder release. To update later, point a newer
   Builder at the same folder.
4. **Copy ROM:** Drag your ROM onto the window or browse for it (`.bin`, `.md`,
   or `.gen`). It is copied into the project only after passing checksum
   verification.
5. **Pre-render Soundtrack:** Extracts and renders all music and sound effects
   from your ROM, taking roughly 4 minutes and ~265 MB of disk space. You can
   choose the target sound chip: **YM3438** (default) or **YM2612**. Keep the
   window open while it finishes.
6. **Build Executable:** Generates the C++ source and compiles the game. This
   takes several minutes, or longer on slower hardware.
7. **Create Shortcut:** Creates **StreetsOfRageRecompilation** (launches the
   game directly) and **StreetsOfRageRecompilation Launcher** (opens a settings
   window with all launch options). On Windows and Linux these are placed on
   your desktop. On macOS they are created as two app bundles inside a
   `StreetsOfRageProject` folder—either in Applications or your home directory—and
   the game bundle includes everything it needs to run, including your ROM.

Click **Finish**, then double-click **StreetsOfRageRecompilation** to play. See
[Playing](Playing.md) for controls and features.

If any step fails, the Builder displays the trailing lines of its log output.
Resolve the underlying issue (such as a missing dependency) and re-run that
step.

## Building by hand

Run every command from the root of the repository. The `scripts/*.py` helpers
behave identically across all three platforms and rely only on Python's standard
library: run them as `py .\scripts\NAME.py` on Windows, and `./scripts/NAME.py`
on macOS and Linux.

### Step 1: Install the tools

You will need Git, CMake 3.24 or newer, Ninja, a C++23-capable compiler, and
Python 3 with Tk support.

The first build also requires internet access. CMake fetches CLI11, yaml-cpp,
zlib, libpng, SDL3_mixer, and SDL3 (if not already installed), along with
Genesis Plus GX and libFLAC for the soundtrack renderer. It also sets up the
embedded CPython runtime used by **1 PLAYER AI ASSIST**: Windows downloads an
official prebuilt package, while macOS and Linux compile it once (around two
minutes). That runtime is completely isolated from any other Python installed on
your system.

#### Windows

Open PowerShell as Administrator and install the required tools with
[WinGet](https://learn.microsoft.com/windows/package-manager/winget/):

```powershell
winget source update
```

```powershell
winget install --exact --id Git.Git
```

```powershell
winget install --exact --id Kitware.CMake
```

```powershell
winget install --exact --id Ninja-build.Ninja
```

```powershell
winget install --exact --id Python.Python.3.14
```

```powershell
winget install --exact --id MartinStorsjo.LLVM-MinGW.UCRT
```

The toolchain uses [llvm-mingw](https://github.com/mstorsjo/llvm-mingw) (Clang,
LLD, and libc++ for Windows—about 1 GB, with no Visual Studio or Windows SDK
required). Binaries target the Universal C Runtime (UCRT), so they run out of
the box on modern Windows systems.

**Close the terminal and open a new PowerShell window** so the newly installed
tools appear on `PATH`, then verify everything is available:

```powershell
x86_64-w64-mingw32-clang --version   # aarch64-w64-mingw32-clang on Windows on ARM
```

```powershell
git --version; cmake --version; ninja --version; py --version
```

#### macOS

Install Xcode Command Line Tools, then install the remaining dependencies via
[Homebrew](https://brew.sh):

```bash
xcode-select --install
```

```bash
brew install cmake ninja python python-tk
```

Both Apple Silicon and Intel Macs are supported. Make sure CMake, your compiler,
and SDL3 target the same CPU architecture.

#### Linux

The commands below apply to Ubuntu and other Debian-based distributions. First,
install the compiler and core build tools:

```bash
sudo apt update
```

```bash
sudo apt install build-essential cmake git ninja-build python3 python3-tk pkg-config
```

Verify that `cmake --version` reports 3.24 or newer. CMake will also compile
SDL3 from source, which requires the standard desktop development headers:

```bash
sudo apt install libasound2-dev libpulse-dev libx11-dev libxext-dev \
  libxrandr-dev libxcursor-dev libxfixes-dev libxi-dev libxss-dev \
  libxkbcommon-dev libdrm-dev libgbm-dev libgl1-mesa-dev libegl1-mesa-dev \
  libdbus-1-dev libudev-dev libwayland-dev libdecor-0-dev
```

### Step 2: Get the source

Building only requires the current commit of the main repository and each
submodule, so a shallow clone is enough:

```bash
git clone --depth 1 --shallow-submodules --recurse-submodules https://github.com/RuiNelson/StreetsOfRageProject.git
```

```bash
cd StreetsOfRageProject
```

If you already cloned without submodules, or want to reset submodules back to
the exact commits pinned by this repository:

```bash
git submodule update --init --recursive --checkout --depth 1
```

### Step 3: Obtain a compatible ROM

Git does not store the game's generated C++ source, because it is produced
directly from your ROM. Place a 512 KiB *Streets of Rage* / *Bare Knuckle*
(`JUE` Rev. A) image at:

```text
StreetsOfRageRecompilation/rom/SOR.bin
```

It must match these exact checksums:

| Property | Value                                                              |
| -------- | ------------------------------------------------------------------ |
| Size     | `524288` bytes                                                     |
| CRC32    | `4052E845`                                                         |
| MD5      | `59a3b22a1899461dceba50d1ade88d3a`                                 |
| SHA-256  | `95d7efb98e97f4ffffe68257aef9a855034a36a41b86cf9d332d129f30cb2d4b` |

No other ROM revision is supported. If you have a Super Magic Drive (`.smd`)
dump, convert it to a raw binary dump first.

#### Legal and preservation considerations

The cleanest way to obtain this image is a personal dump of a physical
cartridge you own or are explicitly authorized to access, created with a
compatible Mega Drive cartridge dumper. Follow your dumper's instructions and
verify the output against the checksums above. Beyond legal compliance, this
supports preservation: the image's provenance is clear, rather than relying on an
unverified download.

Copyright, archival-copy, reverse-engineering, and anti-circumvention laws vary
significantly by jurisdiction. Owning a cartridge does not automatically grant
the right to redistribute its ROM, upload it, include it in this repository, or
bypass technical protection measures. Check the laws that apply to you before
dumping or using a ROM; this project offers technical documentation, not legal
advice.

Keep your ROM private, use it only as permitted by law, and never share it with
the project or its community. Git ignores ROM images—never commit or
redistribute them.

### Step 4: Build and run

The first command generates the C++ source and compiles a release build
(generation is required after every fresh clone). The second renders the
lossless soundtrack from your ROM (~4 minutes, ~265 MB)—you can skip it and the
game will still run using real-time chip emulation, though audio quality is
noticeably worse. The third launches the configuration window; **the very first
run may take a moment to initialize**.

#### Windows

```powershell
py .\scripts\generate_cpp_and_build.py --release
```

```powershell
py .\scripts\render_soundtrack.py
```

```powershell
py .\scripts\play.py
```

#### macOS

```bash
./scripts/generate_cpp_and_build.py --release
```

```bash
./scripts/render_soundtrack.py
```

```bash
./scripts/play.py
```

#### Linux

```bash
./scripts/generate_cpp_and_build.py --release
```

```bash
./scripts/render_soundtrack.py
```

```bash
./scripts/play.py
```

See [Playing](Playing.md) for controls, video options, and everything else the
game supports.

### Building again

Re-run the generate-and-build command whenever your ROM, analysis data, or the
recompiler changes. Omit `--release` for a debug build, which is recommended when
working on the codebase. The soundtrack only needs to be re-rendered if the
soundtrack renderer itself changes.
