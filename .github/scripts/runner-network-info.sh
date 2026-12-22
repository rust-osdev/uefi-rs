#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
#
# Logs the CI runner's identity and network state. This helps to debug
# network test failures that only happen on some runners.

set -u

echo "runner: ${RUNNER_NAME:-unknown}, image: ${ImageOS:-unknown} ${ImageVersion:-unknown}, host: $(hostname)"

# Region and VM size from the Azure instance metadata service, if reachable.
curl -sS -m 3 -H Metadata:true \
    "http://169.254.169.254/metadata/instance/compute?api-version=2021-02-01" \
    | jq -c '{location, vmSize, zone}' || true

# slirp, QEMU's user networking, forwards the guest's DNS queries to the
# first name server in this file.
ls -l /etc/resolv.conf
cat /etc/resolv.conf
resolvectl status || true
resolvectl statistics || true
dig +time=2 +tries=1 example.com || true
curl -sS -m 10 -o /dev/null \
    -w 'curl http://example.com/: %{http_code} in %{time_total}s\n' \
    http://example.com/ || true
