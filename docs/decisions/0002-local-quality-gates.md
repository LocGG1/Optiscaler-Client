# 0002 — Validação por risco e proteção de commits locais

Estado **aceito** em 30/11/2026.

## Contexto

O custo e o alcance das verificações variam entre mudanças pequenas, funcionalidades, fluxos críticos e releases. O cliente atual usa C# e Avalonia. Verificações Rust e frontend se aplicam quando seus projetos e fluxos fizerem parte do escopo autorizado.

## Decisão

Classificar cada trabalho pela matriz em [TESTING.md](../TESTING.md). A aprovação exige os resultados das verificações aplicáveis ao nível, incluindo evidências manuais e revisão independente onde previstas. Os scripts POSIX encapsulam verificações locais reutilizáveis. A matriz, os comandos de produto e as evidências de plataforma definem a aplicação ao OptiScaler Client.

Registrar um hook de pre-commit na configuração Git local para verificar whitespace e escanear o índice com Gitleaks e redação integral. O registro convive com hooks já instalados e preserva o caminho de hooks configurado. Semgrep usa regras locais revisadas. jscpd compara clones com a referência `HEAD` no escopo selecionado.

## Consequências

A ativação do hook exige registro por clone e uma versão Git compatível. As verificações que dependem de contexto, plataforma ou revisão entram no plano da tarefa. Falhas e lacunas obrigatórias são registradas antes da aprovação. Consulte o procedimento reproduzível em [TESTING.md](../TESTING.md) e a evidência executada em [PROJECT_STATE.md](../PROJECT_STATE.md).
