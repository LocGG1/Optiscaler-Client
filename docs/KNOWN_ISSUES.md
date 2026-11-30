# Limitações e pendências conhecidas

| Estado | Item | Consequência |
| --- | --- | --- |
| Parcial | O build Release, o ciclo da janela e os cenários críticos com dados descartáveis têm evidência no Windows x64. A navegação completa e a compatibilidade com outros dados e plataformas seguem pendentes. | A referência cobre os fluxos e formatos exercitados. [Evidências experimentais](legacy-audit/EXPERIMENTS.md) |
| Aberto | O NuGet emitiu `NU1900` ao consultar os dados de vulnerabilidade durante a restauração. | A compilação terminou com as dependências disponíveis localmente. A avaliação pelo feed depende do acesso ao índice do NuGet. |
| Aberto | No segundo CI Windows, a leitura de controle do Node aceitou a fixture com ACL de negação e interrompeu o smoke WebView2. A validação Linux x64 passou. | O ajuste local verifica a recusa no IPC do cliente. O fechamento da matriz aguarda confirmação no runner Windows. [Evidências do Windows](PROJECT_STATE.md#windows-no-ci) |
| Bloqueia M3 | As seis entregas técnicas de M2 estão pendentes. | A matriz de paridade F01–F09 depende dos fluxos implementados e aceitos no novo cliente. [Pré-requisitos de M3](PROJECT_STATE.md#pré-requisitos-de-m3) |
| Aberto | O PowerShell bloqueia os lançadores `.ps1` e o alias `python` do WindowsApps falhou na sessão auditada. | Use `npm.cmd`, `codex.cmd` e o interpretador resolvido pelo UV. |
| Monitorar | RustSec marca `chrono` no lockfile como sem manutenção (`RUSTSEC-2026-0543`). A árvore efetivamente ativada pelo cliente nas plataformas avaliadas exclui esse crate. | Reavaliar a árvore se um recurso ou plataforma passar a usar `chrono`. [Advisory](https://rustsec.org/advisories/RUSTSEC-2026-0543.html) |

Este registro reúne problemas observados e lacunas de verificação. Acrescente evidência e condição de fechamento quando o diagnóstico mudar.

## Auditoria funcional do legado

| Evidência em `f24058f` | Verificação pendente |
| --- | --- |
| No Windows, a análise recuperou o manifesto local pendente e deixou o externo pendente. Uma reinstalação substituiu o backup externo do original. Desinstalações parciais apagaram backups, e a remoção por nome apagou arquivos alheios. | Estender a caracterização ao startup completo, às modalidades de instalação e ao Linux. Testar recuperação durável, nova tentativa e preservação dos originais na futura implementação. [I01–I10](legacy-audit/EXPERIMENTS.md#instalação-restauração-e-recuperação) |
| Busca e favoritos ativos provocaram perda de registros em disco no Windows. O reescaneamento perdeu parte dos metadados do jogo redetectado e a remoção permitiu reaparecimento em memória. | Estender aos filtros e fontes restantes. Na futura implementação, testar as mutações da biblioteca integral e a conservação de preferências por identidade. [LIB-01–LIB-06](legacy-audit/EXPERIMENTS-LIBRARY.md) |
| A configuração é escrita diretamente e inclui parâmetros de autenticação de proxy e chave SteamGridDB. Componentes têm critérios de integridade e estratégias de publicação de cache diferentes. | Caracterizar permissão de gravação, proxy reconfigurado durante operação, arquivo inválido, cache parcial e retomada em ambiente descartável. [Dados e falhas](legacy-audit/DESKTOP-DATA.md#constatações-e-hipóteses) · [Rede e componentes](legacy-audit/COMPONENTS.md#constatações-estáticas-e-hipóteses) |
| Windows e Linux têm caminhos e permissões diferentes. O bundle Flatpak e a receita Flathub expõem diretórios diferentes. | Executar fluxos de biblioteca, gamepad, GPU, shell e instalação no Linux nativo e nos pacotes. [Contratos desktop](legacy-audit/DESKTOP-DATA.md#contratos-desktop-por-plataforma) |
| Varreduras recursivas, chamadas repetidas de capa, hashes e cópias estão no código. O custo relativo permanece hipótese. | Medir scan, primeira capa, abertura do cache e instalação/lote com tamanho de biblioteca, disco e estado do cache registrados. [Descoberta](legacy-audit/DISCOVERY.md#constatações-e-hipóteses) · [Instalação](legacy-audit/INSTALLATION.md#segurança-e-falhas) · [Cache](legacy-audit/COMPONENTS.md#constatações-estáticas-e-hipóteses) |
