# Neptune + Cool Fox

**Experimental Windows x64 launcher and Xbox compatibility runtime, based on Neptune (VIctory Edit.).**

![Platform](https://img.shields.io/badge/platform-Windows%20x64-blue)
![Language](https://img.shields.io/badge/language-Rust-orange)
![Status](https://img.shields.io/badge/status-experimental-yellow)

Neptune + Cool Fox combines the Rust-based VIctory runtime with a configurable Windows launcher, a 16 GB system RAM profile, and a texture queue that alternates retries with fresh requests. It prepares the local execution environment and translates console graphics and API operations for Windows.

> [!IMPORTANT]
> This is a work in progress, not a finished emulator or native PC port. No game executable, proprietary game assets or third-party runtime DLLs are distributed here. Use only files you are legally authorized to use.

## Contents

- [Features](#features)
- [How the launcher works](#how-the-launcher-works)
- [Requirements](#requirements)
- [Build and launch](#build-and-launch)
- [Launcher options](#launcher-options)
- [Graphics and memory profiles](#graphics-and-memory-profiles)
- [Controls](#controls)
- [Logs and troubleshooting](#logs-and-troubleshooting)
- [Project structure](#project-structure)
- [Limitations and development priorities](#limitations-and-development-priorities)
- [Credits and license](#credits-and-license)

## Features

| Feature | Description |
| --- | --- |
| RAM16 profile | Reduces selected host and GPU memory allocations. |
| AnyXboxX profile | Reduces GPU draw-data window allocations. |
| Shader cache | Prepares shaders locally and reuses cached translations. |
| Texture scheduling | Alternates retry requests with fresh requests. |
| Graphics translation | Uses the VIctory runtime to translate console graphics operations. |
| Series S path | Renders at 720p with compatible FidelityFX upscaling to 1080p. |
| Series X path | Uses the 4K rendering path. |
| Optional frame generation | Advanced OptiScaler integration. |
| Diagnostics | Check-only mode, logs and frametime recording. |
| Local data | Keeps saves, temporary files and caches separate from source code. |

## How the launcher works

```mermaid
flowchart TD
    A[Play-Neptune-CoolFox.cmd] --> B[runtime/play.ps1]
    B --> C[Configure memory, graphics and local data]
    C --> D[runtime/victory.exe]
    D --> E[Executable loading and console API compatibility]
    D --> F[Graphics and shader translation]
    E --> G[Game execution]
    F --> G
```

The command script configures local directories and passes options to the PowerShell launcher. The PowerShell launcher selects the memory and rendering profiles, checks for an existing runtime process, and optionally prepares the shader cache. The Rust executable performs the actual runtime work. The launcher does not download game files.

## Requirements

The following are setup requirements and testing guidance, not validated minimum hardware specifications.

| Component | Requirement or guidance |
| --- | --- |
| Operating system | Windows x64 with a compatible Direct3D 12 environment |
| CPU | x64 processor |
| GPU | Direct3D 12 compatible GPU and current drivers |
| System RAM | 16 GB profile available; more memory may help |
| VRAM | Standard profile targets a 16 GB card; reduced-allocation profiles available |
| Build tools | Git, rustup, Visual Studio C++ Build Tools and Windows SDK |
| Local files | Matching BCPack format table and your lawfully obtained compatible game files |
| Optional | Compatible FidelityFX upscaler DLL or OptiScaler release |

## Build and launch

### 1. Clone the repository

```powershell
git clone https://github.com/Miogames/Neptune-CoolFox.git
cd Neptune-CoolFox
```

Install [Rust through rustup](https://rustup.rs/) and Visual Studio Build Tools with the C++ workload and Windows SDK. The repository pins its Rust MSVC toolchain in [rust-toolchain.toml](rust-toolchain.toml).

### 2. Supply the BCPack format table

Copy the matching table from your local Neptune source to:

```text
crates/victory-formats/src/bcpack-tables.bin
```

Verify the file:

```powershell
Get-FileHash .\crates\victory-formats\src\bcpack-tables.bin -Algorithm SHA256
```

Expected SHA-256:

```text
1F1D4760419202BB5672F0C428CE51E456B5D08FBAEC8F371D043FD94E01C36B
```

This file is intentionally excluded from the repository. Use only an authorized copy.

### 3. Build the runtime

```powershell
cargo build --locked --release -p victory
Copy-Item target/release/victory.exe runtime/
```

The launcher expects `runtime/victory.exe`.

### 4. Configure your local executable path

Replace the example with your actual local path:

```powershell
$env:VICTORY_GAME_EXE = 'E:\your-game-folder\game_scarlett_master.exe'
```

Set this variable again if you open a new PowerShell session.

### 5. Check executable binding

```powershell
.\Play-Neptune-CoolFox.cmd --ram16 --check
```

A successful check does not establish that gameplay is fully compatible.

### 6. Start the launcher

```powershell
.\Play-Neptune-CoolFox.cmd --ram16
```

The first normal launch prepares the shader cache if the completion marker is absent. Subsequent launches can reuse it. Preparation time varies by hardware and workload.

## Launcher options

### Standard command launcher

| Command | Purpose |
| --- | --- |
| `Play-Neptune-CoolFox.cmd` | Standard profile with shader preparation |
| `Play-Neptune-CoolFox.cmd --ram16` | Reduced-memory profile |
| `Play-Neptune-CoolFox.cmd --anyxboxx` | Reduced GPU allocation profile |
| `Play-Neptune-CoolFox.cmd --check` | Binding check without gameplay |
| `Play-Neptune-CoolFox.cmd --ram16 --check` | Binding check with RAM16 profile |

Use at most one profile flag followed optionally by `--check`. The command launcher disables automatic A-button presses, enables frametime recording and defaults the display mode to 1920x1080 when no display mode is already defined.

### Advanced PowerShell options

See [runtime/play.ps1](runtime/play.ps1) for the actual implementation.

| Option | Purpose |
| --- | --- |
| `-Game` | Required local executable path |
| `-Ram16` | Reduced-memory profile |
| `-AnyXboxX` | Reduced GPU allocation profile |
| `-CheckOnly` | Bind without starting gameplay |
| `-Warm` | Prepare shader cache if completion marker is absent |
| `-SeriesX` | Explicitly select Series X rendering |
| `-FsrDll` | Compatible local FidelityFX DLL path |
| `-OptiScaler` | Extracted compatible OptiScaler folder |
| `-FrameGen` | Optional frame generation; requires OptiScaler |
| `-Upscaler` | Upscaler selection; defaults to xess |
| `-NoThin` | Disable thin draw-call translation |
| `-NoAutoA` | Disable automatic A-button presses |
| `-FrametimeDump` | Request frametime CSV recording |

When calling the PowerShell script directly, configure local cache and save environment variables yourself; the standard command launcher normally sets them.

## Graphics and memory profiles

| Rendering path | Internal resolution | Behavior |
| --- | --- | --- |
| Series S | 1280x720 | Upscales to 1920x1080 using a compatible FidelityFX DLL |
| Series X | 4K | Fallback when no compatible upscaler DLL is found |

A 1080p display setting alone does not enable Series S. The standard launcher can discover a compatible `amd_fidelityfx_upscaler_dx12.dll` beside `runtime/play.ps1`. Third-party DLLs are not included.

### Memory allocation settings

| Setting | Standard | AnyXboxX | RAM16 |
| --- | ---: | ---: | ---: |
| GPU draw-data windows | 3072 MB | 1024 MB | 1024 MB |
| GPU buffer copies | 1024 MB | 1024 MB | 1024 MB |
| Host memory window grid | 1024 KiB | 1024 KiB | 512 KiB |
| Command-list pool | 512 MB | 512 MB | 128 MB |

These settings configure individual allocations, not total system RAM or VRAM limits. Other experimental optimizations include on-demand texture mip levels, changed-byte copies, slot eviction, shader-code release after pipeline creation and finer-grained memory refreshes.

### Performance expectations

The comments in the upstream-derived launcher report approximately 16–17 FPS in Series S mode and approximately 14 FPS in Series X mode in the first room on an RTX 5070 Ti / Core i7-14700 test machine (November 25, 2026). These are source-reported historical observations, not independently reproduced benchmarks for this repository. No FPS target is guaranteed.

## Controls

The launcher documents these mappings; actual behavior depends on runtime compatibility.

| Input | Action |
| --- | --- |
| Click game window / F9 | Mouse look |
| F9 / Alt+Tab | Release mouse pointer |
| WASD | Move |
| Left / right mouse | Right / left trigger respectively |
| Shift / Ctrl | Stick clicks |
| Space / Backspace / X / Y | A / B / X / Y |
| Q / E | Bumpers |
| Esc / Tab | Menu / View |
| F10 | Toggle on-screen figures |
| F12 | Screenshot |

## Logs and troubleshooting

```text
user-data/
├── cache/          Shader cache and optional frametime data
├── saves/          Saves and runtime data
├── temp/           Temporary files
└── logs/
    ├── check.log   Most recent check-only run
    └── play.log    Most recent normal run
```

| Problem | Suggested check |
| --- | --- |
| Game executable not found | Verify the path and VICTORY_GAME_EXE. |
| Runtime executable missing | Build the runtime and copy victory.exe to runtime/. |
| BCPack build error | Confirm the matching table and SHA-256. |
| Slow first launch | Inspect play.log for shader preparation. |
| High memory usage | Try the RAM16 profile. |
| Unexpected 4K rendering | Check whether a compatible FidelityFX DLL was found. |
| Runtime already running | Close the existing victory.exe session. |
| Missing textures or lighting | May be an existing runtime limitation; record logs. |

Back up important saves. Remove sensitive local paths and personal information from logs before sharing them. Include your hardware, driver version, commit ID, launcher options and error details when reporting a problem.

## Project structure

```text
Neptune-CoolFox/
├── Play-Neptune-CoolFox.cmd
├── runtime/play.ps1
├── apps/victory/             Command-line runtime
├── crates/
│   ├── victory-core/         Shared utilities and configuration
│   ├── victory-formats/      Format and texture decoding
│   ├── victory-game/         Game-specific handling
│   ├── victory-gpu/          Graphics and resources
│   ├── victory-hle/          High-level console API compatibility
│   ├── victory-loader/       Executable loading
│   ├── victory-pe/           Portable Executable parsing
│   ├── victory-pipeline/     Pipeline caching
│   └── victory-shader/       Shader translation
├── docs/                     Architecture and asset policy
├── tests/                    Test fixtures
├── tools/                    Experimental developer utilities
├── xtask/                    Build and policy tooling
├── Cargo.toml
├── Cargo.lock
├── README-upstream.md
└── LICENSE
```

Additional documentation: [Architecture](docs/architecture.md), [Ray-tracing notes](docs/fork-ray-tracing.md), [Asset policy](docs/asset-policy.md), [Developer tools](tools/README.md) and [Upstream notes](README-upstream.md). Developer test scripts contain machine-specific paths and are not the recommended standard launcher.

## Limitations and development priorities

Upstream notes document rendering defects, incomplete ray-traced lighting, missing textures, device loss and limited hardware testing. Successful executable binding or boot does not mean a title is fully playable.

Potential development priorities, not release promises:

- Validate builds and runtime behavior on additional NVIDIA and AMD GPUs.
- Measure RAM16 memory consumption and performance.
- Improve texture stability, graphics correctness and shader compatibility.
- Improve launch diagnostics and dependency handling.
- Document reproducible tests and hardware-specific results.

## Credits and license

Based on Neptune (VIctory Edit.), with work from Cool Fox and the VIctory contributors. The upstream lineage includes VIctory, victory-fork, victory-amd and subsequent community contributions.

See [README-upstream.md](README-upstream.md) for original credits and history, [LICENSE](LICENSE) for licensing terms, and [docs/asset-policy.md](docs/asset-policy.md) for asset restrictions.

Do not commit game files, proprietary assets, locally supplied DLLs, build binaries, personal saves or caches.
