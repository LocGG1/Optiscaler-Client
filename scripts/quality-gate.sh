#!/bin/sh
set -eu

case "${1:-}" in
    1|2|3|4) level=$1; shift ;;
    *) printf '%s\n' "Uso: sh $0 <1|2|3|4> [-- <comando> [argumentos...]]" >&2; exit 2 ;;
esac
if [ "$#" -gt 0 ]; then
    if [ "$1" != -- ] || [ "$#" -lt 2 ]; then
        printf '%s\n' 'Informe um comando completo após --.' >&2
        exit 2
    fi
    shift
elif [ "$level" -ge 2 ]; then
    printf '%s\n' 'Os níveis 2 a 4 exigem um comando ou uma suíte após --.' >&2
    exit 2
fi

if ! git diff --cached --check >/dev/null 2>&1; then
    printf '%s\n' 'Falha em git diff --cached --check. Revise o índice.' >&2
    exit 1
fi
if ! git diff --check >/dev/null 2>&1; then
    printf '%s\n' 'Falha em git diff --check. Revise as alterações rastreadas fora do índice.' >&2
    exit 1
fi
printf 'Nível %s: verificações de whitespace do Git passaram.\n' "$level"

if [ "$#" -gt 0 ]; then
    printf 'Nível %s: executando o comando obrigatório informado.\n' "$level"
    "$@"
fi
printf '%s\n' 'Conclua as verificações e evidências aplicáveis do nível antes de aprovar.'
