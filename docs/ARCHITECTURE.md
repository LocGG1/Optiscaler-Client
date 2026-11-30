# Arquitetura

## Cliente atual

O projeto [OptiscalerClient.csproj](../OptiscalerClient.csproj) reúne aplicação desktop, serviços e modelos. [Program.Main](../Program.cs) inicia Avalonia e prepara a proteção de renderização no Windows. [App.OnFrameworkInitializationCompleted](../App.axaml.cs) registra a integração desktop no Linux e cria a janela principal.

| Área | Pontos de entrada e dependências relevantes |
| --- | --- |
| Interface | [Views](../Views/) contém AXAML e code-behind. [MainWindow](../Views/MainWindow.axaml.cs) e [ManageGameWindow](../Views/ManageGameWindow.axaml.cs) são pontos de entrada para fluxos de jogo. [Languages](../Languages/) e [Styles](../Styles/) contêm recursos da interface. |
| Estado e arquivos | [AppPaths](../Services/AppPaths.cs) resolve a raiz de dados. [GamePersistenceService](../Services/GamePersistenceService.cs), [ProfileManagementService](../Services/ProfileManagementService.cs) e [StartupMigrationService](../Services/StartupMigrationService.cs) são pontos de partida para investigar leitura, gravação e compatibilidade. |
| Plataforma | [PlatformServiceFactory](../Services/PlatformServiceFactory.cs) seleciona serviços de shell, GPU, gamepad e DLSSG para SM75/SM86. [GameScannerService](../Services/GameScannerService.cs) seleciona scanners conforme a plataforma. |
| Instalação e rede | [GameInstallationService](../Services/GameInstallationService.cs), [BackupStoreService](../Services/BackupStoreService.cs) e [ComponentManagementService](../Services/ComponentManagementService.cs) são pontos de partida para rastrear efeitos em disco. [NetworkService](../Services/NetworkService.cs) centraliza caminhos de rede. |
| Distribuição | O [workflow de release](../.github/workflows/release.yml) publica alvos Windows x64, Linux x64 e Linux ARM64. [packaging](../packaging/) e [flake.nix](../flake.nix) registram formatos e integrações de distribuição. |

A cadeia principal é `Program → App → MainWindow`. O code-behind da janela compõe serviços e aciona descoberta, perfis, metadados e instalação. A janela de jogo e o lote também compõem dependências e escolhem opções antes de chamar o mesmo instalador. O estado de interface, os modelos persistidos e a detecção de arquivos convergem em `Game`. Os serviços de configuração, componentes e scanner registram eventos por `DebugWindow`, e o gerenciador de componentes retém estado compartilhado e interage com diálogos. [Ciclo e superfícies](legacy-audit/DESKTOP-DATA.md) · [Instalação](legacy-audit/INSTALLATION.md) · [Componentes](legacy-audit/COMPONENTS.md)

A perda de registros com filtros e a corrupção do backup na reinstalação têm evidência experimental Windows. A reconfiguração de HTTP durante download tem evidência estática e continua como caso de teste. [Resultados experimentais](legacy-audit/EXPERIMENTS.md) · [Rede e cache](legacy-audit/COMPONENTS.md)

## Arquitetura da migração

Uma aplicação desktop com UI React/TypeScript empacotada localmente e um backend Rust no processo Tauri 2. O backend é o único escritor do novo perfil e o responsável pelos efeitos sobre jogos. A primeira fatia abre uma cópia de biblioteca pela janela real, em leitura. O [roteiro](ROADMAP.md) ordena a introdução de escrita, rede e instalação. Os ADRs fixam as [fronteiras e dependências](decisions/0004-desktop-boundaries.md), a [transação no jogo](decisions/0005-install-recovery.md) e os [dados do usuário](decisions/0006-data-compatibility.md).

### Módulos e sentido das dependências

Organizar sob uma árvore nova de produto, com frontend e um pacote Cargo que exponha biblioteca e binário desktop. Os nomes abaixo designam módulos, criados à medida que cada entrega os usa. O binário compõe os serviços uma vez. Os testes do núcleo chamam a biblioteca diretamente.

| Responsável | Entrada, saída e limite |
| --- | --- |
| React, por tela | Biblioteca, Gerenciar, lote, componentes, perfis, configurações, onboarding e ajuda. Mantém seleção, busca, filtros, ordenação de exibição, foco, mensagens traduzidas e estado de diálogo. Um cliente IPC TypeScript converte DTOs em props. Controles visuais, navegação e tokens de tema podem mudar mantendo o contrato das ações. |
| `desktop` e `ipc` | Inicialização, capacidades de janela, validação dos DTOs, ciclo das operações e tradução de erros. Composição injeta implementações concretas nos casos de uso. Somente esta borda conhece Tauri. Fecha a janela soltando subscrições e conduz a operação a um ponto seguro antes da saída normal. |
| `library`, `discovery`, `metadata` | A biblioteca integral é dona da identidade, revisão e preferências. Scanners por fonte produzem observações com origem e completude. A análise de binários produz fatos com validade própria. Metadados resolvem capas, ícones, sentinelas e compatibilidade com a ordem de fallback auditada. Resultados atrasados se aplicam por identidade e revisão, preservando edições e remoções. |
| `profiles` | Modelo de perfil, padrão, modo fácil/avançado e regras sobre INI por canal. Calcula um patch de chaves, incluindo atalhos por jogo e divergências. A escrita no jogo passa pela mesma proteção de recuperação da instalação. |
| `components` | Resolve seleção fixada, automática, custom e desabilitada, canal, arquitetura, GPU e dependências em um conjunto de artefatos. Define layout e validação esperados por componente, gerencia versões, imports e cache. Entrega uma referência a uma geração validada que o instalador mantém em uso até terminar. |
| `components::client_updates` | Checagem manual e no startup compartilham fonte de releases e transporte HTTP. Compara tags, registra em preferências a última versão notificada e a dispensa. Devolve versão disponível, atual ou consulta indisponível. O adaptador desktop abre a página após a ação do usuário. |
| `install` | Planeja rápida, automática, manual, lote, atualização, restauração e desinstalação. Resolve destino, conflitos, aviso anti-cheat e confirmações. Calcula efeitos, mantém journal, backup e recibo. O lote executa uma transação por jogo e devolve um resultado por item. |
| `integrations` | Regras de elegibilidade e planos específicos de RenoDX, NR/Bridge, Wine/Proton e SM86. Efeitos de arquivo passam por `install`. Efeitos externos têm pré-condição, consentimento, resultado verificável e registro de recuperação próprio. |
| `infra` | Formatos legados e persistência, confinamento de caminhos, escrita durável, cofre do usuário, HTTP, arquivos compactados e diferenças Windows/Linux. Expõe leitura/escrita e erros tipados aos casos de uso. Abertura de URL, desktop, GPU e entrada têm adaptadores por SO. |

O fluxo de chamada é janela → comando → caso de uso → adaptador. Regras puras trabalham com valores Rust. Usar `struct`, `enum`, `Result` e tipos distintos para IDs e caminhos relativos validados. Introduzir um `trait` estreito quando houver duas implementações de plataforma ou quando o teste precisar simular uma falha de I/O. Composição explícita permite testar a mesma política usada no desktop.

### Contrato da janela

Comandos têm DTOs Serde versionados, nomes de campo estáveis e espelho TS testado com os mesmos exemplos JSON de sucesso e erro. Identificadores e revisões viajam como strings opacas. A UI discrimina estados por enum e traduz mensagens por código. Os nomes abaixo fixam as operações públicas essenciais.

| Comando | Requisição → resposta e regra |
| --- | --- |
| `get_library` | → `{revision, games, warnings}`. Projeção pública integral com IDs, preferências e estado observado. Caminhos de exibição e referências de imagem são informativos. A UI deriva a vista. |
| `change_game` | `{gameId, expectedRevision, change}` → revisão confirmada. Patch enumerado (favorito, renomear, ocultar, reordenar, remover). Rejeitar revisão obsoleta e recarregar. Adicionar usa seleção nativa confirmada. Remover o registro atua só na biblioteca. |
| `start_scan` | Fontes e opções conhecidas → `operationId`. Escaneia raízes aprovadas e reconcilia com o estado corrente. Reporta falha por fonte. |
| `acquire_component` | Seleção de catálogo ou referência de importação obtida pelo seletor → `operationId`. Sucesso identifica versão e geração utilizáveis. |
| `plan_install` / `apply_plan` | IDs de jogo/componentes, modo e opções → plano mantido pelo backend com token, revisão, impacto e confirmações. Aplicar recebe apenas token e decisões. O backend trava o destino e revalida arquivos, versão e elegibilidade, invalida plano vencido e associa uma única operação ao token. Rápida e lote usam as mesmas verificações. |
| `list_pending_operations`, `get_operation`, `cancel_operation`, `recover_game` | Enumerar o store do perfil devolve IDs de operação e de destino inclusive após remover um jogo da biblioteca. Consultar por ID devolve fase, sequência, progresso opcional, resultado por alvo e ação disponível. Cancelar pede parada em fronteira segura. Recuperar por ID de operação readquire o lock do destino e reconcilia o journal. Testar reinício sem GameId na biblioteca nem IDs na janela. |
| Preferências, perfis e credenciais | Comandos específicos carregam/gravam preferências ou perfil por ID. A UI recebe somente o estado do cofre. Um comando de substituição de segredo aceita entrada uma vez, sem eco. Exportação INI usa destino confirmado em seletor nativo. |

O retorno inicial de uma operação longa permite conectar um canal de progresso. A UI consulta o snapshot após conectar ou reconectar e descarta mensagens com sequência antiga. O snapshot terminal determina sucesso, falha, cancelamento concluído ou recuperação pendente. O journal é a evidência em disco para operações de jogo. O painel pode reconstruir pendências mesmo após perder todos os eventos IPC.

Erro público contém `code`, `operationId` quando existir, `phase`, `recoveryAction` opcional e detalhes permitidos por código. Argumento inválido pede correção, conflito exige refazer o plano, ocupado permite aguardar, acesso negado pede rever o acesso, disco cheio exige liberar espaço, rede/offline/rate limit admitem nova tentativa delimitada. Integridade inválida impede publicação. Cofre indisponível permite adiar autenticação. Estado parcial identifica itens pendentes e oferece recuperação. O log Rust associa causa e fase a um ID e omite segredos, cabeçalhos, URLs com parâmetros sensíveis e caminhos pessoais. Só publicar a revisão ou o estado instalado após confirmação durável.

### Downloads e cache

1. Resolver a seleção uma vez em `ArtifactKey` (componente, canal, versão, variante, arquitetura e fonte). Registrar política de origem, tamanho/digest esperados quando publicados, layout obrigatório e, para SM86, manifesto embarcado fixado e verificação de certificado no Windows. Manter separado o grau de confiança na origem do hash medido localmente. Um pacote custom exige seleção explícita e fica identificado como importado.
2. O adaptador HTTP pertence à aplicação. Cada operação retém um cliente com a configuração de proxy vigente no início. Uma reconfiguração vale para novas operações. Preservar sistema, CONNECT e SOCKS5. Informar o proxy efetivo e exigir decisão antes de trocar a rota em caso de configuração explícita inválida. Aceitar origens de catálogo configuradas e confirmadas, verificar HTTPS e redirecionamentos por política, limitar timeout, tentativas e volume, respeitar espera do servidor. Credenciais são vinculadas à origem ou ao proxy correto.
3. Uma aquisição por chave compartilha o resultado entre consumidores. Cancelar uma espera preserva o trabalho dos demais. Baixar em temporário exclusivo, no volume do cache. Reiniciar uma transferência incompleta é o comportamento inicial. Validar comprimento disponível, hash esperado e estrutura/arquivos obrigatórios antes de publicar. Havendo apenas metadados estruturais, registrar essa limitação e a origem. Uma divergência com hash conhecido impede instalação e reuso.
4. Extrair ZIP/7z em diretório privado novo. Checar entradas e destinos sob uma raiz aberta, volumes/segmentos inválidos, nomes equivalentes no destino, links/reparse points e arquivos especiais. Limitar contagem, tamanho expandido e bytes realmente escritos. Revalidar identidade dos diretórios na escrita. Publicar a geração completa via troca durável de índice no mesmo volume. Falha, cancelamento ou falta de espaço mantém a versão anterior utilizável, inclusive ao repetir import custom.
5. Conservar catálogos utilizáveis em erro e permitir instalação offline com geração válida. Validar caches antigos antes de promovê-los. Leitores fixam uma geração durante o uso. A limpeza confirmada remove somente objetos próprios daquela categoria, sem referências ativas. Journals, originais e configurações têm proprietários e raízes distintos. Reinício remove temporários órfãos identificados após consultar referências e operações pendentes.

O índice de cache guarda ID da fonte, ID do release e hashes. URLs de transporte com userinfo ou parâmetros assinados não entram no índice, recibo ou journal. Resolver links temporários novamente ao repetir a requisição. Antes de aplicar um plano, conferir os bytes efetivamente preparados contra o inventário da geração e repetir a política de confiança do componente. Para SM86, conferir tamanho e SHA-256 fixados e, no Windows, o thumbprint esperado das DLLs proxy também no reuso. Testar corrupção posterior à publicação com rede desligada. A divergência bloqueia a aplicação antes de tocar o jogo.

### Plataformas e riscos de entrega

| Risco observável | Decisão e prova exigida |
| --- | --- |
| Arquivo ocupado no Windows, arquivo aberto substituível no Linux, volumes distintos ou removíveis | O adaptador de arquivos declara as garantias de lock, identidade, substituição e sincronização do destino. Interromper com estado recuperável se faltar garantia exigida. Exercitar NTFS, filesystem Linux local e indisponibilidade da unidade. |
| Flatpak enxerga raízes diferentes do host | Resolver XDG e permissões reais de cada pacote. Seletor/portal concede a raiz escolhida quando disponível. Uma biblioteca inacessível aparece offline. Testar Flatpak do bundle e receita Flathub, com biblioteca externa. |
| GPU, gamepad, shell e ações especiais variam por ambiente | Publicar capacidades efetivas com motivo de indisponibilidade. Testar foco/entrada na janela real, Wine/Proton em prefixo descartável e SM86 somente no subconjunto Windows pertinente. Um processo auxiliar que possa alterar estado externo precisa de verificações antes/depois e revisão própria antes de habilitar a ação. |
| Acesso da WebView a arquivos e rede | Recursos locais e CSP restritiva. Emitir referência de mídia pelo ID com tamanho e tipo permitidos. Conteúdo da wiki/notas é texto sanitizado ou abre no navegador por ação específica. Capacidade de comando limitada à janela local declarada. Testar recusa de janela e origem fora do escopo. |
| Duas versões do cliente ou edição externa do jogo | Perfil novo separado, transição de escritor por instalação e detecção de divergência por conteúdo. Exibir conflito antes de sobrescrever. Incluir jogo movido, alias de caminho e edição de INI nas fixtures. |
| Diferenças de distribuição ou perda de superfície funcional | Acompanhar F01–F09 até janela, reinício e pacote. Preservar aviso manual/automático de nova versão e abertura da página de release. O gate 4 inclui artefatos e arquiteturas efetivamente distribuídos. [Formatos e plataformas](legacy-audit/COMPONENTS.md#distribuição-e-plataformas) |

As asserções de paridade e de correção estão no [mapa](MIGRATION_MAP.md). O histórico distingue o que foi observado no Windows, o que foi lido no código e o que o novo cliente deverá provar em cada plataforma. [Experimentos](legacy-audit/EXPERIMENTS.md) · [Pendências](KNOWN_ISSUES.md)
