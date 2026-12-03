#!/bin/sh
exec "$ZED_TSGO_PROXY_NODE" -- "${0%/*}/tsgo-proxy.cjs"
