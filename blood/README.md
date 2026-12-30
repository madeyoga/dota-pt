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

### "clang failed without a verifiable depfile"

Blood hides the compiler's own message here. One cause is having several Visual
Studio versions: Clang picks the newest, even if that one lacks the C++ tools,
and then finds no Windows headers. Load the settings of an install that has them,
then build in the same window:

```powershell
$vs = & "C:\Program Files (x86)\Microsoft Visual Studio\Installer\vswhere.exe" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
cmd /k "call `"$vs\VC\Auxiliary\Build\vcvars64.bat`" && powershell"
```

## Differences from the Rust version

- It does not create the settings or the GSI file.
- On Wayland the overlay is centered: Blood's app runner ignores the position
  there. On Linux it also needs Clang 19 and `wgpu-native` v29 in `/usr/local`.

`package.blood` pins the compiler version because Blood does not keep backward
compatibility before 1.0.
