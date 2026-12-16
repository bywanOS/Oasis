#!/bin/bash
exec ssh -i ~/.ssh/id_ed25519 -o IdentitiesOnly=yes -o StrictHostKeyChecking=accept-new -o ProxyCommand="python3 ~/workspace/nomad-win32/proxyconnect.py %h %p" -o ConnectTimeout=20 -o BatchMode=yes ALWAN@100.121.88.3 "$@"
