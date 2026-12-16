#!/usr/bin/env bash
# Fails when a tracked (or staged) file holds something private: a calendar's secret iCal link, a private key, an API
# token, or a copy of a private settings file. CI runs it on every push. To run it before each commit too:
#   ln -s ../../install/check-secrets.sh .git/hooks/pre-commit
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 2

fail=0
# Copies of private files that must never be committed, whatever they are called
bad_names=$(git ls-files --cached | grep -E '(^|/)user_settings\.local\.toml($|[^/]*$)|\.bak-[0-9]+$|(^|/)\.creds$|(^|/)\.env$' |
  grep -v -E '\.example$|/tests/fixtures/')
if [[ -n "$bad_names" ]]; then
  echo "Private files are tracked:" >&2
  echo "$bad_names" | sed 's/^/  /' >&2
  fail=1
fi

# Secret values. Tests hold made-up examples, so they are left out.
pattern='calendar\.google\.com/calendar/ical/[^ "]*/private-[0-9a-f]{20,}|-----BEGIN [A-Z ]*PRIVATE KEY-----|gh[pousr]_[A-Za-z0-9]{30,}|sk-[A-Za-z0-9_-]{30,}|AKIA[0-9A-Z]{16}'
hits=$(git grep --cached -I -n -E "$pattern" -- . ':!*/tests/*' ':!install/check-secrets.sh' 2>/dev/null)
if [[ -n "$hits" ]]; then
  echo "Possible secrets in tracked files (values not shown):" >&2
  echo "$hits" | cut -d: -f1,2 | sed 's/^/  /' >&2
  fail=1
fi
[[ $fail -eq 0 ]] && echo "No private files or secrets found."
exit $fail
