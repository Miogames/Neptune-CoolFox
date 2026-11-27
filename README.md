# Neptune + Cool Fox

Windows x64 VIctory launcher and runtime source, with a 16 GB system RAM profile and a texture queue that alternates retries with fresh requests. Based on Neptune (VIctory Edit.), with work from Cool Fox and the VIctory contributors. See [upstream notes and credits](README-upstream.md) and [license](LICENSE).

## Build and run

Use the pinned Rust MSVC toolchain and Visual Studio C++ build tools. Copy the matching BCPack format table from your local Neptune source to `crates/victory-formats/src/bcpack-tables.bin` before building. Its SHA-256 is 1F1D4760419202BB5672F0C428CE51E456B5D08FBAEC8F371D043FD94E01C36B. The launcher expects the compiled executable in the runtime folder.

```powershell
cargo build --locked --release -p victory
Copy-Item target/release/victory.exe runtime/
$env:VICTORY_GAME_EXE = 'E:\your-game-folder\game_scarlett_master.exe'
.\Play-Neptune-CoolFox.cmd --ram16 --check
.\Play-Neptune-CoolFox.cmd --ram16
```

The check binds the executable without starting gameplay. Saves, caches and logs go under user-data beside the launcher. The optional Series S FidelityFX path requires a compatible upscaler DLL supplied locally. See [launcher options](runtime/play.ps1).
