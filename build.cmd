@echo off
rem Builds dota-pt.exe. Double-click it, or run .\build.cmd in any window.
rem It loads the settings of a Visual Studio install that has the C++ tools, for this build only.
setlocal
cd /d "%~dp0"
set "code=1"

for %%i in (blood.exe) do set "blood=%%~$PATH:i"
if not defined blood (
    echo Blood was not found. Install it as the README describes, then try again.
    goto end
)

rem Windows does not replace a program that is running.
tasklist /fi "imagename eq dota-pt.exe" /nh 2>nul | "%SystemRoot%\System32\find.exe" "dota-pt.exe" >nul
if not errorlevel 1 (
    echo dota-pt is running. Right-click its icon next to the clock, choose Quit, then try again.
    goto end
)

if defined VCToolsInstallDir goto build
set "PATH=%PATH%;%ProgramFiles(x86)%\Microsoft Visual Studio\Installer"
set "vs="
for /f "usebackq delims=" %%i in (`vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "vs=%%i"
if not defined vs goto no_tools
call "%vs%\VC\Auxiliary\Build\vcvars64.bat" >nul
rem That can change the folder.
cd /d "%~dp0"
if not defined VCToolsInstallDir goto no_tools

:build
echo Building dota-pt.exe...
blood build -o dota-pt.exe
set "code=%errorlevel%"
if "%code%"=="0" (echo Done. You can start dota-pt.exe now.) else (echo The build failed. The reason is above.)
goto end

:no_tools
echo No Visual Studio install with the C++ tools was found. In the Visual Studio Installer, add
echo "Desktop development with C++" to one of them, then try again.

:end
echo.
pause
exit /b %code%
