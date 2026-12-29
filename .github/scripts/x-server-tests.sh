#!/bin/sh
# Runs the tests that ask a real X server, which `cargo test` leaves out since a machine may have
# none: the ignored tests of `src/hotkey/x11/`, on the virtual X server of the image (Xvfb). Fails
# when none of them ran: a test renamed or moved away would otherwise pass unseen.
#
#   x-server-tests.sh
set -eu

log=$(mktemp)
trap 'rm -f "$log"' EXIT

# In a file first, so that a failure of cargo stops the script with its own code. The options of
# `cargo test` in the CI, so that nothing is built again.
status=0
xvfb-run --auto-servernum \
  cargo test --locked --workspace --all-features --bin exile-market -- --ignored hotkey::x11:: \
  > "$log" 2>&1 || status=$?
cat "$log"
if [ "$status" -ne 0 ]; then
  exit "$status"
fi

if ! grep -qE '^test result: ok\. [1-9][0-9]* passed' "$log"; then
  echo "No test asked the X server"
  exit 1
fi
