@echo off
setlocal
pushd "%~dp0\.."
if errorlevel 1 exit /b 1
set "ROOT=%CD%"

cargo build --release
if errorlevel 1 goto :failed

if not exist dist mkdir dist
tar -a -c -f "dist\bidforge-windows-x86_64.zip" -C "%ROOT%\target\release" bidforge.exe -C "%ROOT%" LICENSE THIRD-PARTY-NOTICES.md -C "%ROOT%\docs" RUNNING.txt
if errorlevel 1 goto :failed

echo Created dist\bidforge-windows-x86_64.zip
certutil -hashfile "dist\bidforge-windows-x86_64.zip" SHA256
tar -tf "dist\bidforge-windows-x86_64.zip"
popd
exit /b 0

:failed
popd
exit /b 1
