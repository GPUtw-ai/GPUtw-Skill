#!/usr/bin/env bash
# metadata.version in SKILL.md must match the version stamped in the other entry files,
# the plugin manifests and the MCP package (the skill and the MCP server share one version).
set -euo pipefail
cd "$(dirname "$0")/../.."
V=$(sed -n 's/^  version: "\(.*\)"$/\1/p' SKILL.md | head -1)
[ -n "$V" ] || { echo "FAIL: no metadata.version in SKILL.md"; exit 1; }
fail=0
for f in README.md README.en.md CHANGELOG.md AGENTS.md GEMINI.md SKILL.en.md; do
  grep -q "V$V" "$f" || { echo "FAIL: $f does not mention V$V"; fail=1; }
done
for f in .claude-plugin/plugin.json .claude-plugin/marketplace.json gemini-extension.json mcp/package.json; do
  got=$(python3 -c "import json,sys; print(json.load(open(sys.argv[1]))['version'])" "$f")
  [ "$got" = "$V" ] || { echo "FAIL: $f version $got != $V"; fail=1; }
done
grep -q "VERSION = '$V'" mcp/src/server.ts || { echo "FAIL: mcp/src/server.ts VERSION != $V"; fail=1; }
[ $fail -eq 0 ] && echo "OK: version $V in sync"
exit $fail
