# dota-pt in Blood

The same overlay as [`crates/`](../crates), written in
[Blood](https://github.com/anomalyco/blood) to compare the two. It uses the
settings and GSI file the Rust version creates, so run that once first. Close
one version before starting the other: they share a port.

## Run it on Windows

Blood's Windows support is experimental. You need:

- LLVM 19 or newer, for `clang` and `lld-link`: `winget install LLVM.LLVM`
- Visual Studio Build Tools with the C++ workload and a Windows SDK
- Blood 0.0.27, from its [installer](https://github.com/anomalyco/blood/blob/v0.0.27/docs/windows-bootstrap.md#install-it)

Then, in this folder:

```powershell
blood test
blood build -o dota-pt-blood.exe
.\dota-pt-blood.exe
```

Stop it with Ctrl+C.

## Differences from the Rust version

- It does not create the settings or the GSI file.
- On Wayland the overlay is centered: Blood's app runner ignores the position
  there. On Linux it also needs Clang 19 and `wgpu-native` v29 in `/usr/local`.

`package.blood` pins the compiler version because Blood does not keep backward
compatibility before 1.0.
