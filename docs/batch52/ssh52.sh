#!/bin/bash
# ssh52.sh <remote-command...>  — SSH ke laptop via proxy 3130
exec ssh -o BatchMode=yes -o ConnectTimeout=30 -o StrictHostKeyChecking=accept-new -o UserKnownHostsFile=/home/hatch/.ssh/known_hosts -o ProxyCommand="python3 /home/hatch/workspace/nomad-win32/proxyconnect.py %h %p" -i /home/hatch/.ssh/id_ed25519 ALWAN@100.121.88.3 "$@"
