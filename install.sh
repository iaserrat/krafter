#!/bin/sh
{
# Parse the whole script before running it, including when piped from curl.
set -eu

fail() {
  echo "krafter: $*" >&2
  exit 1
}

home="${KRAFTER_HOME:-$HOME/.krafter}"

# Builds the plugin's binary, checks it reports the plugin's version, and points
# the `krafter` shim at this copy so skills on Codex and pi can call it.
verify() {
  launcher="$1/bin/krafter"
  [ -f "$launcher" ] || fail "Cannot find $launcher. Agent install paths may have changed."
  want=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$1/crates/krafter/Cargo.toml" | head -n 1)
  got=$(sh "$launcher" --version) || fail "Build failed; see $home/build.log, fix the problem and rerun this installer."
  [ "$got" = "krafter $want" ] || fail "Expected krafter $want, got: $got"
  echo "$got"
  mkdir -p "$home/bin"
  printf '#!/bin/sh\nexec "%s" "$@"\n' "$launcher" >"$home/bin/krafter"
  chmod +x "$home/bin/krafter"
}

main() {
  case "${1-}" in
    --help|-h)
      echo "Usage: sh install.sh [claude codex pi]"
      echo "Without arguments, offers the agents found on PATH. Builds before reporting success."
      return
      ;;
  esac
  case "$(uname -s)" in
    Darwin|Linux) ;;
    *) fail "Use macOS, Linux, or WSL." ;;
  esac

  agents="$*"
  if [ "$#" -eq 0 ]; then
    agents=""
    for agent in claude codex pi; do
      if command -v "$agent" >/dev/null 2>&1; then
        if [ ! -r /dev/tty ] || [ ! -w /dev/tty ]; then
          fail "No terminal. Pass the agents explicitly: sh install.sh codex"
        fi
        printf 'Install or update krafter for %s? [Y/n] ' "$agent" >/dev/tty
        IFS= read -r answer </dev/tty || fail "Selection cancelled."
        case "$answer" in
          ''|y|Y|yes|YES) agents="$agents $agent" ;;
          n|N|no|NO) ;;
          *) fail "Expected yes or no. Rerun to select agents." ;;
        esac
      fi
    done
  fi
  [ -n "$agents" ] || fail "No agents selected; nothing installed. Install an agent CLI if none was found on PATH."
  for agent in $agents; do
    case "$agent" in
      claude|codex|pi) ;;
      *) fail "Unknown agent: $agent. Choose claude, codex, or pi." ;;
    esac
    command -v "$agent" >/dev/null 2>&1 || fail "$agent is not on PATH."
  done
  command -v cargo >/dev/null 2>&1 || fail "Install Rust from https://rustup.rs, then rerun."
  command -v git >/dev/null 2>&1 || fail "Install Git, then rerun."
  command -v "${CC:-cc}" >/dev/null 2>&1 || fail "Install a C compiler (macOS: xcode-select --install; Debian/Ubuntu: sudo apt install build-essential)."

  echo "Installing or updating for:$agents. Close existing agent sessions before starting a new one."
  for agent in $agents; do
    echo "Preparing $agent..."
    case "$agent" in
      claude)
        plugins=$(claude plugin list --json)
        source="${CLAUDE_CONFIG_DIR:-$HOME/.claude}/plugins/marketplaces/krafter"
        if [ -d "$source" ]; then
          claude plugin marketplace update krafter
        else
          claude plugin marketplace add iaserrat/krafter
        fi
        verify "$source"
        if printf '%s\n' "$plugins" | grep -Eq '"id"[[:space:]]*:[[:space:]]*"krafter@krafter"'; then
          claude plugin update krafter@krafter
        else
          claude plugin install krafter@krafter --scope user
        fi
        ;;
      codex)
        plugins=$(codex plugin list --marketplace krafter --json)
        source="${CODEX_HOME:-$HOME/.codex}/.tmp/marketplaces/krafter"
        if [ -d "$source" ]; then
          codex plugin marketplace upgrade krafter
        else
          codex plugin marketplace add iaserrat/krafter
        fi
        verify "$source"
        # Marketplace upgrade also refreshes configured plugins; add only new installs.
        if ! printf '%s\n' "$plugins" | grep -Eq '"pluginId"[[:space:]]*:[[:space:]]*"krafter@krafter"'; then
          codex plugin add krafter@krafter
        fi
        ;;
      pi)
        packages=$(NO_COLOR=1 pi list)
        # pi list groups user and project packages; this installer owns user installs.
        if printf '%s\n' "$packages" | awk '
          /^User packages:/ { user = 1; next }
          /^Project packages:/ { user = 0 }
          user && $1 == "git:github.com/iaserrat/krafter" { found = 1 }
          END { exit !found }
        '; then
          pi update git:github.com/iaserrat/krafter
        else
          pi install git:github.com/iaserrat/krafter
        fi
        source="${PI_CODING_AGENT_DIR:-$HOME/.pi/agent}/git/github.com/iaserrat/krafter"
        verify "$source"
        ;;
    esac
    echo "$agent: installed; binary verified."
  done
  case ":$PATH:" in
    *":$home/bin:"*) ;;
    *) echo "Codex and pi skills call krafter from PATH. Add this line to your shell profile: export PATH=\"$home/bin:\$PATH\"" ;;
  esac
  echo "Installation complete. Start new sessions in:$agents"
}

main "$@"
}
