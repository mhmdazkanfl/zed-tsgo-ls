@echo off
setlocal DisableDelayedExpansion
"%ZED_TSGO_PROXY_NODE%" -- "%~dp0tsgo-proxy.cjs"
exit /b %errorlevel%
