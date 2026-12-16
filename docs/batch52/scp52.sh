#!/bin/bash
# scp52.sh <local> <remote-path>
exec scp -o BatchMode=yes -o ConnectTimeout=30 -o StrictHostKeyChecking=accept-new -o UserKnownHostsFile=/home/hatch/.ssh/known_hosts -o ProxyCommand="python3 /home/hatch/workspace/nomad-win32/proxyconnect.py %h %p" -i /home/hatch/.ssh/id_ed25519 "$@"
