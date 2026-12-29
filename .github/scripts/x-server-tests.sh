#!/bin/sh
# Runs the tests that ask a real X server, which `cargo test` leaves out since a machine may have
# none, on the virtual X server of the image (Xvfb). They are found by their need, not by their
# place: each lives in a module named `x_server_tests` and is ignored for the reason "asks a real
# X server". Fails unless as many passed as `src/` marks so: a test moved out of such a module,
# or ignored there for another reason, would otherwise go unseen.
#
#   x-server-tests.sh
set -eu

# `grep -c` fails when it counts none: the comparison below tells it.
marked=$(find src -name '*.rs' -exec cat {} + | grep -cF '#[ignore = "asks a real X server' || true)

log=$(mktemp)
trap 'rm -f "$log"' EXIT

# In a file first, so that a failure of cargo stops the script with its own code. The options of
# `cargo test` in the CI, so that nothing is built again.
status=0
xvfb-run --auto-servernum \
  cargo test --locked --workspace --all-features --bin exile-market -- --ignored x_server_tests:: \
  > "$log" 2>&1 || status=$?
cat "$log"
if [ "$status" -ne 0 ]; then
  exit "$status"
fi

passed=$(sed -n 's/^test result: ok\. \([0-9][0-9]*\) passed.*/\1/p' "$log")
if [ "$marked" -eq 0 ] || [ "$passed" != "$marked" ]; then
  echo "Tests that ask an X server: ${passed:-none} passed, $marked marked in src/"
  exit 1
fi
