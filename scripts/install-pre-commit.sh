#!/bin/sh
set -eu

hook=optiscaler-pre-commit
event=pre-commit
command='gitleaks git --staged --redact=100 --no-banner && { git diff --cached --check >/dev/null 2>&1 || { printf "%s\n" "pre-commit: falha em git diff --cached --check. Revise o índice." >&2; exit 1; }; }'
root=$(git rev-parse --show-toplevel)
cd "$root"

# Probe config-based hooks without writing Git configuration.
if ! git -c "hook.$hook-probe.command=true" -c "hook.$hook-probe.event=$event" \
    hook list "$event" | grep -Fxq "$hook-probe"; then
    printf '%s\n' 'Este Git não oferece suporte a hooks registrados via configuração.' >&2
    exit 2
fi

if git config --get-regexp "^hook\.$hook\." >/dev/null; then
    if [ "$(git config --get-all "hook.$hook.event")" = "$event" ] &&
       [ "$(git config --get-all "hook.$hook.command")" = "$command" ] &&
       git hook list "$event" | grep -Fxq "$hook"; then
        printf '%s\n' 'Hook Gitleaks já registrado.'
        exit 0
    fi
    printf '%s\n' "Configuração existente para $hook preservada. Revise o registro antes de continuar." >&2
    exit 2
else
    status=$?
    [ "$status" -eq 1 ] || exit "$status"
fi

git config --local --add "hook.$hook.command" "$command"
if ! git config --local --add "hook.$hook.event" "$event"; then
    git config --local --fixed-value --unset "hook.$hook.command" "$command"
    exit 1
fi
git hook list "$event" | grep -Fxq "$hook"
printf '%s\n' 'Hook Gitleaks registrado neste repositório.'
