#!/usr/bin/env bash
# SessionStart hook. In a cloud session, puts the Node 24 that
# scripts/cloud-setup.sh installed first on PATH. Does nothing locally.
if [ "${CLAUDE_CODE_REMOTE:-}" = true ] && [ -n "${CLAUDE_ENV_FILE:-}" ] && [ -x /opt/node24/bin/node ]; then
  echo 'export PATH="/opt/node24/bin:$PATH"' >> "$CLAUDE_ENV_FILE"
fi
exit 0
