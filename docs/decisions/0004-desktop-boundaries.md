# 0004 — Fronteiras do cliente desktop e dependências

**Estado** — Aceito para o desenho em 30/11/2026. Detalha a direção do [ADR 0001](0001-scope-and-migration.md). Os contratos comportamentais do [ADR 0003](0003-critical-legacy-parity.md) continuam sendo os oráculos da migração.

## Contexto

No cliente de referência, várias janelas compõem serviços, reconfiguram o cliente de rede e podem persistir a coleção exibida. A reinstalação após interrupção pode perder o original. Estas responsabilidades precisam de um proprietário identificável mesmo que a janela feche. A evidência está nas [superfícies desktop](../legacy-audit/DESKTOP-DATA.md), na [aquisição de componentes](../legacy-audit/COMPONENTS.md) e nos [experimentos](../legacy-audit/EXPERIMENTS.md).

## Decisão

Adotar uma única aplicação modular. A árvore nova conterá um pacote Cargo com binário desktop e biblioteca de casos de uso, e um pacote frontend com TypeScript estrito. Um módulo Rust possui cada estado persistido e expõe operações de negócio. A janela conhece apenas DTOs públicos, IDs e resultados. Um adaptador por família de I/O implementa as diferenças reais entre Windows e Linux. Processos auxiliares se restringem a integrações de plataforma que os exijam. A lista de módulos, o protocolo de operações e os erros públicos estão na [arquitetura](../ARCHITECTURE.md).

Usar recursos web distribuídos com o binário, definir CSP e habilitar somente capacidades necessárias à janela local. Declarar os comandos da aplicação no `AppManifest::commands` e listar permissões por janela. O registro em `invoke_handler` por si só disponibiliza os comandos próprios por padrão. Verificar a combinação no build e por chamada real de uma WebView sem permissão. No backend, selecionar raízes via adaptador nativo, validar identidade, autorização, limites e revisão no momento do uso. Permitir apenas ações específicas de shell e destino. A GUI opera com os privilégios da sessão. [Capacidades do Tauri 2](https://v2.tauri.app/security/capabilities/) · [Comandos e canais](https://v2.tauri.app/develop/calling-rust/)

### Dependências diretas por necessidade

A configuração `security.capabilities` enumera as capacidades ativas. O teste de contrato compara todos os handlers registrados com a lista do manifesto e as permissões concedidas, inclusive após adicionar uma janela ou comando. Cada grant identifica a janela e a operação autorizadas.

| Etapa de adoção | Escolha e motivo | Condição para uso |
| --- | --- | --- |
| Janela e IPC | Tauri 2, `tauri-build`, CLI e `@tauri-apps/api` da mesma geração. React, React DOM e TypeScript com Vite para empacotar recursos locais. | Manter lockfiles de Cargo e npm. Confirmar troca de DTO e ciclo de vida em WebView2 e WebKitGTK com os pré-requisitos de cada pacote. [Pré-requisitos do Tauri](https://v2.tauri.app/start/prerequisites/) |
| Dados | `serde` e `serde_json` para leitores históricos e envelopes novos. `std::path`, `std::fs` e tipos de erro do domínio para os casos usuais. | Começar com JSON para conjuntos do porte conhecido. Manter parsing de fio/disco fora das regras do domínio. Edição de INI preserva linhas e seções conforme o contrato dos perfis. |
| I/O assíncrono e rede | Usar o runtime assíncrono do Tauri. Usar Tokio diretamente só para primitivas usadas pelo fluxo. `reqwest` para o cliente compartilhado por configuração, TLS, proxy e download em streaming. | Deslocar parsing, hashing e I/O bloqueante para trabalho limitado fora da thread da janela. Validar certificados, redirects, proxy do sistema/CONNECT/SOCKS5, cancelamento e resposta parcial nos dois SOs. Complementar resolução nativa do proxy quando necessária. [Documentação de reqwest](https://docs.rs/reqwest/latest/reqwest/) |
| Integridade e arquivos de pacote | `sha2` para SHA-256 interoperável com fixtures e manifests. Decodificador ZIP e decodificador 7z apenas na fatia de aquisição que lê cada formato. | Para aprovar cada decodificador, demonstrar enumeração controlada, leitura com limites reais, seleção de entradas, interrupção, manutenção e licença aceitável. O adaptador do cliente possui a abertura dos destinos e a publicação. |
| Credenciais e filesystem específico | Adaptadores de Windows Credential Manager e de Secret Service conforme [ADR 0006](0006-data-compatibility.md). Para primitivas de arquivo indisponíveis em `std`, usar bindings estreitos de Win32 ou Unix no módulo de plataforma. | Rever backends efetivamente compilados, indisponibilidade do serviço, libs dinâmicas, suporte ARM64 e permissões Flatpak na fatia correspondente. Qualquer `unsafe` precisa de contrato local, alternativa avaliada e revisão dirigida. |
| Scanners e integrações | Adotar leitores de VDF, YAML, SQLite de launchers e PE apenas na fonte que requer o formato. Usar tipos e APIs existentes da plataforma para GPU, entrada e shell quando suficientes. | Confinar consultas a dados de origem abertos em leitura e testar entradas truncadas. SQLite de launcher faz parte da entrada histórica. A persistência do produto segue o ADR 0006. |

Criar módulos quando houver consumidor. Inicialmente basta estado de tela do React e um cliente IPC. Evitar serviço de backend separado, barramento genérico de eventos, framework de injeção e banco para a biblioteca. Reabrir a escolha de armazenamento, paralelismo, índices ou virtualização quando uma medição reproduzível revelar um limite. Avaliar toda dependência direta com versão travada, features mínimas, licença, advisories, manutenção e compatibilidade no gate da fatia. A decisão de arquitetura fixa os contratos. As versões exatas e os decodificadores só serão travados quando houver manifesto de produto e fixture que demonstre compatibilidade.

O [roteiro de adoção](../ROADMAP.md#entregas-após-autorização) liga cada grupo à primeira entrega que o utiliza. A janela inicial depende apenas da pilha desktop/frontend e da leitura JSON. O primeiro escritor do perfil introduz a publicação durável e o cofre. A leitura de launchers, o transporte HTTP, os decodificadores e as primitivas de escrita no jogo entram nos respectivos fluxos. Registrar a versão resolvida, as features e o resultado da fixture junto ao lockfile e à evidência da entrega.

## Consequências

É possível testar a mesma reconciliação e a mesma transação em Rust sem abrir uma janela, e validar separadamente o percurso real via IPC. O custo é manter os DTOs de duas linguagens sincronizados. Exemplos JSON exercitados em ambas, teste da ACL e recarga do estado após reconexão fazem parte da aceitação. O backend passa a responder por consistência após erro ou saída da UI. Os detalhes duráveis estão nos [ADRs de instalação](0005-install-recovery.md) e de [dados](0006-data-compatibility.md).
