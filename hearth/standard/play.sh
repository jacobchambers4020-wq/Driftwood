#!/bin/sh
set -eu
cd "$(dirname "$0")"
exec ./driftwood "$PWD/scene"
