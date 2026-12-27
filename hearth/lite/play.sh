#!/bin/sh
cd "$(dirname "$0")" || exit 1
log="$PWD/launch.log"
umask 077
chmod u+x ./driftwood || exit 1
echo "Starting Driftwood Lite. First load may take a minute."
echo "Startup log is in $log"
export RUST_BACKTRACE=1
export MESA_VK_WSI_PRESENT_MODE="${MESA_VK_WSI_PRESENT_MODE:-fifo}"
{
 uname -sm
 echo "Desktop ${XDG_SESSION_TYPE:-unknown}"
 if command -v vulkaninfo >/dev/null && command -v timeout >/dev/null; then
   timeout 5 vulkaninfo --summary 2>&1 | grep -E 'deviceName|driverName|ERROR'
 fi
 ./driftwood "$PWD/scene"
 status=$?
 echo "Exit status $status"
} >"$log" 2>&1
if [ "$status" -ne 0 ]; then
 head -45 "$log"
 echo "Please share launch.log for troubleshooting."
fi
exit "$status"
