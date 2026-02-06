@echo off
setlocal enabledelayedexpansion

set VERSION=%~1
if "%VERSION%"=="" set VERSION=0.1.0

set REGISTRY=%~2
if "%REGISTRY%"=="" set REGISTRY=ai-tasker-ui

echo Building AI Tasker UI Docker image...
echo Version: %VERSION%
echo Registry: %REGISTRY%

docker build -t %REGISTRY%:%VERSION% .
docker tag %REGISTRY%:%VERSION% %REGISTRY%:latest

echo Build complete!
echo To push to registry, run:
echo   docker push %REGISTRY%:%VERSION%
echo   docker push %REGISTRY%:latest
