# 0001 — Escopo da infraestrutura e início da migração

**Estado** — Aceito em 29/11/2026.

## Contexto

O cliente distribuído usa C# e Avalonia e tem comportamentos que variam entre Windows e Linux. A auditoria validou ferramentas locais com amostras e consultas. A caracterização do comportamento em execução do produto permanece pendente.

## Decisão

Adotar Rust, Tauri 2, React e TypeScript como direção da migração futura. Nesta etapa, preparar a infraestrutura de desenvolvimento e preservar o código original. Manter decisões verificáveis nestes registros, evidências correntes em [PROJECT_STATE.md](../PROJECT_STATE.md) e contratos a caracterizar no [mapa](../MIGRATION_MAP.md).

## Consequências

O inventário inicial orienta a investigação de paridade. A implementação, as decisões detalhadas da arquitetura-alvo e a transição de distribuição aguardam autorização e evidência. A aprovação desta etapa cobre a infraestrutura de desenvolvimento.
