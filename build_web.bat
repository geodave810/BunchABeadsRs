@echo off
rem Builds the web version of Bunch-a-Beads on this computer.
rem
rem Needs Rust (https://rustup.rs). The first time, it also adds Rust's
rem WebAssembly target and installs Trunk, the tool that turns the program
rem into a web page; that takes a few minutes. After that it's quicker.
rem
rem The finished web version is in beads-app\dist, and zipped as
rem BunchABeads-web.zip. Copy everything in beads-app\dist (or unzip the zip)
rem into the folder on your web site.
setlocal
cd /d "%~dp0"

where cargo >nul 2>nul
if errorlevel 1 (
  echo Rust is not installed. Get it from https://rustup.rs and run this again.
  goto :fail
)

echo Checking Rust's WebAssembly target...
rustup target add wasm32-unknown-unknown
if errorlevel 1 goto :fail

where trunk >nul 2>nul
if errorlevel 1 (
  echo Installing Trunk - first time only, this takes a few minutes...
  cargo install trunk --locked
  if errorlevel 1 goto :fail
)

echo Building the web version...
pushd beads-app
trunk build --release --public-url ./
if errorlevel 1 (
  popd
  goto :fail
)
popd

echo Zipping it...
if exist BunchABeads-web.zip del BunchABeads-web.zip
powershell -NoProfile -Command "Compress-Archive -Path 'beads-app\dist\*' -DestinationPath 'BunchABeads-web.zip'"
if errorlevel 1 goto :fail

echo.
echo Done. The web version is in beads-app\dist, and zipped as BunchABeads-web.zip.
echo Copy everything in beads-app\dist (or unzip the zip) into the folder on your web site.
pause
exit /b 0

:fail
echo.
echo The build stopped because of an error (see above).
pause
exit /b 1
