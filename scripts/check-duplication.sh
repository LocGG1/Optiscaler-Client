#!/bin/sh
set -eu

if [ "$#" -eq 0 ]; then
    printf '%s\n' "Uso: sh $0 <arquivo-ou-diretório>..." >&2
    exit 2
fi
for target do
    if [ ! -f "$target" ] && [ ! -d "$target" ]; then
        printf 'Caminho de análise ausente: %s\n' "$target" >&2
        exit 2
    fi
done

exec jscpd --baseline-from-ref "${JSCPD_BASELINE_REF:-HEAD}" --fail-on-new-clones=0 --fail-on-empty \
    --reporters console --no-colors --no-tips \
    --ignore '**/bin/**,**/obj/**,**/node_modules/**,**/vendor/**,**/target/**,**/dist/**,**/coverage/**,**/mutants.out*/**,**/*.g.cs,**/*.generated.*' \
    -- "$@"
