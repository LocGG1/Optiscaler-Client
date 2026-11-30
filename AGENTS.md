# OptiScaler Client

- Comece por [PROJECT_STATE.md](docs/PROJECT_STATE.md). Leia os demais documentos e carregue as skills pertinentes à tarefa.
- Para `Execute Mx`, abra o prompt do marco indicado no [PLANO.md](PLANO.md) e siga suas regras comuns. Quando solicitado diretamente pelo usuário, o comando autoriza o trabalho daquele marco no escopo descrito, sujeito aos pré-requisitos do [ROADMAP.md](docs/ROADMAP.md#entregas-após-autorização) e aos ADRs aplicáveis. Em M2, execute uma entrega técnica elegível por solicitação.
- Para `Continue Mx`, consulte o checkpoint em [PROJECT_STATE.md](docs/PROJECT_STATE.md) e retome o trabalho autorizado dentro do mesmo marco. Em M2, retome a entrega interrompida ou, após a aprovação da anterior no recorte aplicável, inicie a próxima elegível. Registre pendências obrigatórias e respeite a ordem do roteiro.
- Para `Mostre o progresso`, liste M1–M8 com os estados sustentados pelas evidências. Para `Explique Mx`, resuma o marco ou sua próxima entrega técnica. Ambos são comandos de consulta.
- Preserve o cliente C#/Avalonia e seus dados. A migração para Rust, Tauri 2, React e TypeScript exige autorização específica. Use o [mapa de migração](docs/MIGRATION_MAP.md) para escolher IDs e critérios de paridade e [ARCHITECTURE.md](docs/ARCHITECTURE.md) para fronteiras, dependências, propriedade dos dados e IPC. Preserve localização, métodos de entrada e diferenças entre plataformas nos fluxos afetados.
- Priorize qualidade e confiabilidade, segurança e estabilidade, paridade funcional, manutenção, desempenho medido, continuidade e economia de contexto, nessa ordem.
- Aplique a matriz em [TESTING.md](docs/TESTING.md), incluindo os pontos de entrada reais, as plataformas afetadas e a proteção local de pre-commit para os arquivos preparados. Solicite revisão independente em alterações complexas ou críticas.
- Atualize [PROJECT_STATE.md](docs/PROJECT_STATE.md) quando a sessão mudar o estado do trabalho. Registre decisões duráveis em [docs/decisions](docs/decisions/README.md) e lacunas abertas em [KNOWN_ISSUES.md](docs/KNOWN_ISSUES.md).
- No PowerShell deste ambiente, use `npm.cmd`, `codex.cmd` e o interpretador escolhido pelo UV.
