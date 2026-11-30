#!/bin/sh
set -eu

if [ "$#" -lt 2 ] || { [ ! -f "$1" ] && [ ! -d "$1" ]; }; then
    printf '%s\n' "Uso: sh $0 <arquivo-ou-diretório-de-regras-locais> <alvo>..." >&2
    exit 2
fi
rules=$1
case "$rules" in
    /*|[A-Za-z]:[\\/]*|\\\\*) ;;
    *) rules=./$rules ;;
esac
shift
for target do
    if [ ! -f "$target" ] && [ ! -d "$target" ]; then
        printf 'Caminho de análise ausente: %s\n' "$target" >&2
        exit 2
    fi
done

exec semgrep scan --config="$rules" --oss-only --metrics=off \
    --disable-version-check --no-secrets-validation --error --strict --vim \
    --exclude bin --exclude obj --exclude node_modules --exclude vendor \
    --exclude target --exclude dist --exclude coverage --exclude 'mutants.out*' \
    --exclude '*.g.cs' --exclude '*.generated.*' -- "$@"
