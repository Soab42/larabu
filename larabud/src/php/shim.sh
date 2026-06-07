#!/usr/bin/env bash
# Larabu PHP shim — delegates to the correct PHP version.
#
# Priority (highest first):
#   1. $LARABU_PHP_VERSION env var
#   2. .larabu file in the current or any parent directory
#   3. Global default (symlink at ~/.local/share/larabu/shims/php-default)

set -euo pipefail

find_project_php() {
  local dir="$PWD"
  while [[ "$dir" != "/" ]]; do
    local config="$dir/.larabu"
    if [[ -f "$config" ]]; then
      # .larabu is TOML — extract php_version line
      local ver
      ver=$(grep -E '^\s*php_version\s*=' "$config" 2>/dev/null \
              | head -1 \
              | sed 's/.*=\s*"\?\([0-9.]*\)"\?.*/\1/')
      if [[ -n "$ver" ]]; then
        echo "$ver"
        return
      fi
    fi
    dir=$(dirname "$dir")
  done
}

VERSION="${LARABU_PHP_VERSION:-}"

if [[ -z "$VERSION" ]]; then
  VERSION=$(find_project_php)
fi

if [[ -z "$VERSION" ]]; then
  # Fall back to default symlink
  DEFAULT_LINK="${HOME}/.local/share/larabu/shims/php-default"
  if [[ -L "$DEFAULT_LINK" ]]; then
    exec "$(readlink -f "$DEFAULT_LINK")" "$@"
  fi
  # Last resort: system php
  exec php "$@"
fi

# Resolve binary path for the requested version
# Try versioned binary first, then fallback to bare php
for candidate in "/usr/bin/php${VERSION}" "/usr/local/bin/php${VERSION}" "/usr/bin/php"; do
  if [[ -x "$candidate" ]]; then
    exec "$candidate" "$@"
  fi
done

echo "larabu: PHP ${VERSION} not found. Run 'larabu install php ${VERSION}' to install it." >&2
exit 1
