# Estado do projeto

Atualizado em **30/11/2026**. Referência do legado nesta etapa `f24058f`, branch `migration-rust`.

## Estado atual

- **Primeira entrega F01/F08 implementada.** A árvore `desktop/` contém o cliente Rust + Tauri 2 + React + TypeScript para leitura de cópia da biblioteca. O contrato, os limites e as dependências exatas estão no [ADR 0007](decisions/0007-read-only-library.md). [Evidências e pendências](#entrega-1--biblioteca-em-leitura) · [Roteiro](ROADMAP.md#entregas-após-autorização)

- **M1 concluído.** O Desktop CI aprovou Windows e Linux x64 no commit `693a670`. [Aceite do M1](#aceite-do-m1)
- **M2 em andamento.** A entrega **Importar o perfil e editar a biblioteca (F01, F05, F08)** passou na matriz Windows e Ubuntu x64, incluindo os cofres reais. O aceite aguarda a execução dos seletores em sessões gráficas, Flatpak e as provas de durabilidade. [Checkpoint da entrega](#entrega-2--importar-o-perfil-e-editar-a-biblioteca)
- A infraestrutura local agora aplica quatro níveis de validação por risco. O hook Gitleaks está ativo na configuração Git deste checkout. [Procedimentos de validação](TESTING.md) · [Decisão 0002](decisions/0002-local-quality-gates.md)
- O cliente de referência continua em C# com Avalonia e alvo `net10.0`. O código do legado foi preservado.
- A compilação Release e a abertura e o fechamento do cliente estão verificados no Windows x64. Os pontos críticos de instalação, recuperação e biblioteca têm 16 cenários experimentais reproduzíveis no Windows. [Referência Windows do legado](#referência-windows-do-legado) · [Resultados experimentais](legacy-audit/EXPERIMENTS.md)
- F01–F09 foram caracterizados no código de `f24058f`, com quatro blocos, referências por commit e critérios verificáveis. [Progresso da auditoria funcional](#progresso-da-auditoria-funcional)
- As diretrizes do projeto estão em [AGENTS.md](../AGENTS.md). Este arquivo reúne o estado corrente, as evidências e o próximo trabalho autorizado.

## Fechamento do desenho de arquitetura

| Marco de 30/11/2026 | Resultado |
| --- | --- |
| Checkpoint recebido | A arquitetura de módulos e IPC, o marcador durável de posse do destino e o cenário de interrupção no perfil A seguido de acesso pelo perfil B já estavam registrados. A matriz do ADR 0004 distinguia dependências escolhidas e bibliotecas a selecionar com fixtures. Os ADRs 0005 e 0006 continham os dez critérios de instalação e os seis de biblioteca. |
| Retomada | Vinculados os critérios e dependências às entregas no roteiro. O índice passou a incluir os ADRs 0004–0006 e o mapa aponta para as asserções do novo cliente. A escolha de versões e features acompanha o primeiro manifesto e lockfile de cada fluxo. |
| Revisão cruzada | O arquiteto independente conferiu o roteiro e o índice contra os módulos, os ADRs 0003–0006, o mapa e os 16 critérios. Aprovou o roteiro após delimitar a aceitação por fatia, preservar dados históricos até reconciliação, explicitar as fixtures de I01/I10 e exigir recusa real de IPC desde a primeira janela. |
| Gate documental | Aprovado no Windows x64 sobre os oito documentos do marco (arquitetura, roteiro, mapa, estado, índice e ADRs 0004–0006). Nível 3 pelo desenho de fronteiras de confiança, persistência e recuperação. Em índice e store de objetos temporários, `sh scripts/quality-gate.sh 3 -- <validador documental>` passou em 0,551 s. O validador, com Python selecionado pelo UV, conferiu UTF-8, estrutura de 21 tabelas, 131 links locais (39 com âncora), sete entregas, F01–F09 e os 16 IDs nas tabelas de aceitação e de referência. `git hook run pre-commit` passou em 0,664 s com Gitleaks. A árvore rastreada corresponde a `f24058f` e o índice real foi preservado. |

A evidência de execução disponível para os 16 cenários de referência vem do legado Windows x64.

## Entrega 1 — Biblioteca em leitura

Em 30/11/2026, Windows x64 com Rust MSVC 1.100.1, Node 26.13.1 e WebView2 158.0.4370.45. Gate de nível 3 pela fronteira IPC e pela compatibilidade com `games.json`. A referência é `f24058f` e as fixtures são sintéticas. A [execução manual](../desktop/README.md) usa a mesma fixture de paridade.

| Verificação | Resultado e duração |
| --- | --- |
| Leitor de C# via `dotnet fsi`, com perfil descartável | 2,35 s. Confirmou o reparo Manual/Lutris, a ordem, os empates, a ocultação e a comparação ordinal da busca com a DLL Release do legado. A correção do legado gravou sua cópia descartável. |
| `dotnet build OptiscalerClient.csproj -c Release -r win-x64 --no-restore` | Build do legado após adicionar a árvore desktop em 39,50 s, com 0 erros e 0 avisos. |
| `npm.cmd run tauri -- build --no-bundle -- --locked` e executável Release | Build em 95,03 s. A janela apareceu em 0,36 s e o ciclo abriu e fechou em 0,68 s, com código 0, perfil WebView2 descartável e hash da cópia igual. |
| Suíte WebView2 com `npm.cmd run test:webview` | 8 aberturas em 9,78 s. Validou DTO, IDs, ordem, ocultação, busca, limpeza por botão e Esc, foco, nova abertura e hashes. Conferiu separadamente `[]`, zero bytes, truncamento, registro incompatível, arquivo ausente e acesso negado por ACL real. Confirmou recusa de `get_library` na janela sem grant em cada abertura e bloqueio de navegação externa. |
| Nextest, Clippy e rustfmt | 10 testes passaram. Formatação e Clippy `--all-targets -D warnings` com e sem `webview-smoke` passaram. A sequência final levou 23,35 s. |
| LLVM-COV no leitor Rust | 98,80% das linhas, 94,22% das regiões e 100% das funções instrumentadas no recorte Windows. A execução final levou 4,77 s. |
| Cargo Mutants direcionado a `historical.rs` e `library.rs` | 55 mutantes em 64,42 s. Após acrescentar o teste de IDs em namespaces distintos, a iteração de 23,69 s detectou mais quatro. Total de 40 detectados, 12 inviáveis e três sobreviventes. XOR é equivalente a OR para as flags disjuntas, e o texto interno do visitante Serde vira o mesmo erro público. A variante AND nas flags de abertura Unix depende da validação Linux. |
| ESLint, Node Test Runner, verificação de tipos e build Vite | 5 testes passaram. A sequência levou 5,74 s. |
| Semgrep e jscpd | Passaram com 0 achados em 6 arquivos (7,15 s) e 0 clones novos em 17 arquivos (3,35 s), respectivamente. |
| npm audit e Cargo Audit | npm audit reportou 0 vulnerabilidades. RustSec verificou o lockfile e apontou o aviso de manutenção `RUSTSEC-2026-0543` para `chrono`, sem vulnerabilidades reportadas. |
| Cargo Deny | Fontes, licenças, advisories ativos e restrições passaram para os alvos Windows x64, Linux x64 e Linux ARM64 em 12,55 s, incluindo a busca da base RustSec. A ferramenta emitiu avisos de versões transitivas duplicadas. |
| Revisão independente | Cobriu leitura, limites e IPC. Foram corrigidos o tratamento de jogos sem ID do Heroic, a busca ordinal em Unicode, o limite de registros e a validação da forma dos objetos. |
| Gate local, hook e documentação | Gate de nível 3 e hook passaram em índice e store de objetos isolados com 42 arquivos. Gitleaks sem achados. O validador conferiu 99 links locais e a correspondência entre versões diretas exatas e lockfiles. |

O binário Release local tem SHA-256 `9e2509cf520b82f5f49da986b130750860a1c7b889526872f0805c4e8d0500f2`. A árvore rastreada do legado permanece igual a `f24058f`.

### Linux

Em 30/11/2026, o push autorizado de `53bc480a9297273221729eb745a995e7dc684ee7` criou `migration-rust` no fork `LocGG1/Optiscaler-Client`. A consulta remota confirmou `main` em `f24058f`. O job Ubuntu 24.04 x64 passou em 4 min 02 s com Rust 1.100.1, Node 24 e WebKitGTK 2.52.6. [Job Ubuntu](https://github.com/LocGG1/Optiscaler-Client/actions/runs/46475179035/job/142047291047) · [Critério de aceite](TESTING.md#ci-desktop)

| Verificação Linux | Resultado |
| --- | --- |
| Build nativo e Nextest | Passaram 12 testes, incluindo rejeição de link simbólico e FIFO e conferência de `O_NOFOLLOW` e `O_NONBLOCK` no descritor aberto. |
| Smoke WebKitGTK | Passaram oito aberturas em cerca de 7 s. A suíte confirmou DTO, busca e foco, IPC autorizado e negado, bloqueio da navegação externa, recusa de leitura e preservação dos hashes das cópias. |
| LLVM-COV e Cargo Mutants | 100% das linhas e funções e 95,63% das regiões no leitor instrumentado. Foi detectada a troca de `\|` por `&` nas flags de abertura. |
| Gates estáticos e de dependências | ESLint, build Vite, cinco testes Node, formatação e Clippy passaram. Gitleaks, jscpd e Semgrep passaram sem achados. npm audit reportou 0 vulnerabilidades. Cargo Audit e Cargo Deny passaram, com o aviso de manutenção de `chrono` já registrado. |

A execução de `1edca5e223eecb291c4866908da0dbc82a0e6c53` repetiu o build, os 12 testes Rust, os oito cenários WebKitGTK e os demais gates Linux em 5 min 56 s. LLVM-COV manteve 100% das linhas e funções no leitor, e Cargo Mutants detectou a troca de operador em 7 s. Os caches npm e Rust foram restaurados. [Segundo job Ubuntu](https://github.com/LocGG1/Optiscaler-Client/actions/runs/46477695718/job/142056217078)

### Windows no CI

O job Windows Server 2025 x64 passou no build e nos 10 testes Rust. As seis primeiras aberturas WebView2 passaram. O Git Bash encontrou o `whoami.exe` do ambiente POSIX antes do utilitário Windows e o comando falhou ao processar `/user`, antes do cenário de acesso negado. A execução da matriz terminou com falha nesse passo. [Job Windows](https://github.com/LocGG1/Optiscaler-Client/actions/runs/46475179035/job/142047290426)

A falha foi reproduzida localmente com a mesma precedência no `PATH`. O commit `1edca5e` passou a resolver `whoami.exe` e `icacls.exe` em `System32`. No segundo job Windows, passaram o build, os 10 testes Rust e seis aberturas WebView2. Depois de aplicar a ACL da fixture, `fs.readFile` no Node retornou sucesso. A asserção do script encerrou a suíte antes da chamada real ao leitor por IPC. [Segundo job Windows](https://github.com/LocGG1/Optiscaler-Client/actions/runs/46477695718/job/142056217499)

O ajuste local mantém a aplicação e a restauração da ACL e exige `accessDenied` na resposta do próprio cliente via IPC. A abertura de arquivos usada pelo Node no Windows inclui a flag de backup. A documentação do Win32 descreve como ela pode alterar a checagem para processos com privilégios de backup. A execução hospedada registrou o resultado da leitura, sem identificar os privilégios do processo. [libuv no Node 24.22.3](https://github.com/nodejs/node/blob/v24.22.3/deps/uv/src/win/fs.c) · [CreateFileW](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew)

O gate local de nível 2 passou com ESLint, cinco testes Node e oito aberturas WebView2 no Git Bash. Um controle negativo com uma fixture legível confirmou que o cliente falha no cenário `accessDenied` se o IPC não retornar o envelope esperado.

### Aceite do M1

Em 30/11/2026, o Desktop CI concluiu com sucesso a matriz do commit `693a6700aa474f65cee358e07111240a48b8b715` em `migration-rust`. A suíte usou cópias sintéticas da biblioteca e verificou em ambas as plataformas o DTO, a ordem e os IDs, a busca e a limpeza do filtro, a reabertura, a recusa de IPC na janela sem permissão, a recusa de leitura, a navegação externa bloqueada e os hashes preservados. [Execução #46480429474](https://github.com/LocGG1/Optiscaler-Client/actions/runs/46480429474) · [Critérios da primeira entrega](ROADMAP.md#entregas-após-autorização)

| Ambiente | Evidência |
| --- | --- |
| Windows Server 2025 x64 | O job passou em 6 min 17 s com build nativo, 10 testes Rust e oito cenários WebView2. O cenário `accessDenied` aplicou a ACL real, verificou o erro via IPC e conferiu o hash após restaurar a permissão. [Job Windows](https://github.com/LocGG1/Optiscaler-Client/actions/runs/46480429474/job/142065947513) |
| Ubuntu 24.04 x64 | O job passou em 4 min 45 s com build nativo, 12 testes Rust e oito cenários WebKitGTK 2.52.6. As fixtures de link simbólico e FIFO e a conferência das flags no descritor passaram. Cargo Mutants detectou a troca do operador em 6 s. A cobertura do leitor foi de 100% das linhas e funções e 95,63% das regiões. Os gates estáticos e de dependências passaram. [Job Ubuntu](https://github.com/LocGG1/Optiscaler-Client/actions/runs/46480429474/job/142065946894) |

## Entrega 2 — Importar o perfil e editar a biblioteca

Em 30/11/2026, `Continue M2` retomou o diff sobre `693a670` e preservou a implementação existente em `desktop/`. O gate aplicável é o nível 3. Os cenários locais usam Windows x64, Rust MSVC 1.100.1, Node 26.13.1, WebView2 158.0.4370.45 e perfis e dados sintéticos. [ADR 0008](decisions/0008-native-profile-import.md) · [Critérios da entrega](ROADMAP.md#entregas-após-autorização)

| Critério | Evidência |
| --- | --- |
| F01/F05 — origem, contagens e referências | Conversão de biblioteca, configurações, padrão, overrides e INI. Cópia de mídia com comparação de bytes, registros de backups e cache e confirmação dos hashes da origem. Recusa de JSON truncado e versão futura. A troca de uma origem inválida por uma cópia válida funciona antes de preparar entradas no cofre. |
| F01 — persistência e falhas | Segundo processo recebe perfil ocupado. Falhas injetadas de espaço e permissão preservam a origem e permitem repetir. Saída do subprocesso imediatamente antes do movimento exige repetir. Após o movimento, a reabertura encontra o perfil e a importação repetida é recusada. O estado do cofre foi exercitado com adaptador de teste, incluindo interrupção após escrita e releitura divergente. |
| F08 — LIB-01, LIB-04 e LIB-05 | Favoritar sob busca e favoritos, adicionar pelo executável fora da busca, cancelar e confirmar remoção sob filtro, conferir coleção integral e reabrir sem o filtro ativo. Verificados conflito de revisão, preferências importadas, preservação do diretório do jogo e resposta para a janela autorizada e a janela sem grant. O smoke fornece o executável sintético no retorno do seletor. |
| Legado | `git diff --exit-code f24058f -- '*.cs' '*.axaml' '*.csproj' Languages assets packaging` passou. |

| Verificação local | Resultado e evidência em `artifacts/m2-profile/` |
| --- | --- |
| ESLint, Node Test Runner, TypeScript e Vite | Lint em 1,03 s, sete testes em 0,39 s e build com typecheck em 3,10 s. Logs `npm-lint-final.log`, `npm-test-final.log` e `npm-build.log`. |
| `cargo build --locked --offline --features webview-smoke` e `npm.cmd run test:webview` | Build incremental em 0,64 s e dez aberturas WebView2 em 11,91 s. Logs `smoke-build-final.log` e `webview-final.log`. |
| Rustfmt, Clippy e Nextest | Formatação em 0,20 s, Clippy nos dois conjuntos de features em 2,96 s e 26 testes em 7,26 s, incluindo build. Logs `fmt-check.log`, `clippy.log`, `clippy-smoke.log` e `nextest-final.log`. |
| LLVM-COV e Cargo Mutants | 84,53% das linhas e 78,00% das regiões instrumentadas no núcleo Rust, em 7,40 s. O recorte de mutação selecionou 18 casos, detectou 14 em 109,21 s e detectou os quatro restantes em 32,99 s após incluir asserções de releitura e estado do cofre. Logs `coverage.log`, `mutation.log` e `mutation-recheck.log`. |
| Auditoria de dependências | `npm audit` passou em 0,80 s. Cargo Audit e Cargo Deny passaram em 0,79 s e 2,15 s com a base RustSec local. Cargo Deny verificou licenças, origens, advisories e restrições para Windows x64 e Linux x64/ARM64. Os avisos sobre crates inativos e duplicações transitivas constam em `cargo-audit-final.log` e `cargo-deny-final.log`. |
| Revisão independente, Semgrep, jscpd e hook | A revisão verificou a publicação, as credenciais, o seletor, o IPC e a preservação de dados. Semgrep passou em 8,60 s com duas regras, nove arquivos e zero achados. jscpd encontrou zero clones novos em 31 arquivos, em 1,18 s. Gate e Gitleaks passaram com índice e objetos isolados. Logs `semgrep-final.log`, `duplication-final.log`, `level3.log` e `pre-commit.log`. |

Os logs completos ficam em `artifacts/m2-profile/`. A comparação com o índice isolado do gate anterior confirmou que os 27 arquivos alterados em `desktop/` incluídos em `c9ae1a7` correspondiam à versão validada. O hook Gitleaks passou no commit dos 34 arquivos. A confirmação remota após o primeiro push registrou `main` em `f24058f` e `migration-rust` em `c9ae1a7`.

| Execução | Resultado |
| --- | --- |
| Desktop CI em `c9ae1a7` | Windows Server 2025 x64 passou com 26 testes Rust e dez cenários WebView2, incluindo `nativeImport` e `nativeReopen`. Ubuntu 24.04 x64 passou pelo build Vite, pelas verificações estáticas e pela preparação do WebKitGTK. O Clippy interrompeu o job com `needless_bool` no ramo Linux de `profile/import.rs`. Logs em `ci-run-46535553147/`. [Matriz](https://github.com/LocGG1/Optiscaler-Client/actions/runs/46535553147) |
| Validações locais após a primeira matriz | `1f490cc` acrescentou o teste ignorado por padrão `native_vault_import` para runners descartáveis. No sandbox Windows, o cofre retornou indisponível para as duas credenciais fictícias e o teste do estado pendente passou. A correção `6321cd4` simplificou a expressão de links por plataforma e passou no Rustfmt e nos 26 testes Windows. Logs `native-vault-sandbox-windows-pending.log` e `ci-fix-windows-local.log`. |
| Desktop CI em `6321cd4`, Windows Server 2025 x64 | Job aprovado em 4 min 55 s. Passaram os 26 testes Nextest e os dez cenários WebView2. O teste separado escreveu as duas credenciais fictícias no Credential Manager, confirmou as referências e os valores por releitura e removeu as entradas. [Job Windows](https://github.com/LocGG1/Optiscaler-Client/actions/runs/46536514154/job/142263755043) |
| Desktop CI em `6321cd4`, Ubuntu 24.04 x64 | Job aprovado em 5 min 02 s. Passaram os 29 testes Nextest, os dez cenários WebKitGTK e os dois cenários do Secret Service. O teste confirmou a escrita, a releitura e a remoção das entradas com GNOME Keyring e o estado pendente com barramento indisponível. As verificações estáticas, a mutação Unix e as auditorias de dependências passaram. LLVM-COV registrou 85,03% das linhas e 78,63% das regiões instrumentadas no núcleo Rust. [Job Ubuntu](https://github.com/LocGG1/Optiscaler-Client/actions/runs/46536514154/job/142263754649) |

Os logs da matriz aprovada estão em `ci-run-46536514154/`. O smoke confirmou importação, edição sob filtro, reabertura, hashes da origem e recusa de IPC. A publicação e a recuperação após saída do processo foram exercitadas pelos testes nativos em Windows e Ubuntu. A consulta remota após a matriz registrou `main` em `f24058f`. [Matriz aprovada](https://github.com/LocGG1/Optiscaler-Client/actions/runs/46536514154)

| Validação pendente | Ambiente e condição de aceite |
| --- | --- |
| Seletores reais | Em sessões gráficas descartáveis de Windows e Linux, cancelar e confirmar a escolha da pasta de origem e de um executável inerte. Conferir a revisão da biblioteca e os hashes da origem. |
| Flatpak | Executar o fluxo no sandbox Flatpak do novo cliente. Conferir o acesso aos caminhos concedidos pelos seletores e o comportamento do Secret Service segundo as permissões efetivas. As receitas disponíveis empacotam o cliente C#/Avalonia. |
| Durabilidade | Em ambientes descartáveis com os sistemas de arquivos de destino, interromper a execução nos pontos de publicação e verificar hashes e estado após reinício. As falhas injetadas cobrem a recuperação do processo. |

O Desktop CI usa Xvfb e D-Bus no Ubuntu. O smoke importa pela origem padrão e injeta o caminho do executável. O host local segue sem WSL. A descoberta de jogos aguarda o aceite desta entrega e nova autorização. [Procedimento de aceite](TESTING.md#aceite-da-importação-de-perfil-e-da-edição-da-biblioteca) · [Pendências](KNOWN_ISSUES.md)

## Navegação

| Quando precisar | Arquivo |
| --- | --- |
| Entender as fronteiras atuais e a arquitetura proposta | [ARCHITECTURE.md](ARCHITECTURE.md) |
| Consultar os blocos de evidência e os tipos auxiliares | [Auditoria do legado](legacy-audit/README.md) |
| Ver o que o cliente oferece e a origem de cada afirmação | [FEATURES.md](FEATURES.md) |
| Relacionar uma capacidade a código, riscos e critérios de paridade | [MIGRATION_MAP.md](MIGRATION_MAP.md) |
| Escolher a próxima etapa e seu critério de saída | [ROADMAP.md](ROADMAP.md) |
| Consultar os oito marcos e seus comandos de execução e retomada | [PLANO.md](../PLANO.md) |
| Reproduzir verificações e registrar evidências | [TESTING.md](TESTING.md) |
| Consultar bloqueios, limitações e lacunas | [KNOWN_ISSUES.md](KNOWN_ISSUES.md) |
| Entender decisões aceitas e propostas | [decisions/](decisions/README.md) |

## Evidência transferida da auditoria

- Rust compilou, vinculou e executou uma amostra isolada no Windows com MSVC. A amostra não representa um build do produto.
- O MSBuild avaliou o projeto legado e encontrou referências locais aos 33 pacotes do manifesto de restauração. A compilação e a inicialização Windows foram verificadas posteriormente nesta sessão.
- Serena localizou declarações e referências C#. Context7 retornou documentação do Tauri 2 e o ambiente Windows apresentou Build Tools, SDK e WebView2.

## Verificações da infraestrutura

- A checagem de referências pelo Serena passou. O `cargo audit --no-fetch` apontou `RUSTSEC-2021-0003` para a fixture com `smallvec` `1.6.0` e passou com a fixture `1.6.1`, usando lockfiles temporários e a base RustSec no commit `05e4504a7`. [Base oficial](https://github.com/RustSec/advisory-db)
- A revisão independente identificou lacunas de documentação sobre Lutris, proteções diante de anti-cheat e detecção de atualização. O [mapa](MIGRATION_MAP.md) incorpora as correções.

## Validação da infraestrutura em 30/11/2026

Nível 3 pela mudança na proteção de commits e pela execução de análise local em arquivos do projeto. Os testes usaram Windows com Git Bash e amostras temporárias. A referência do produto C#/Avalonia, os gates Rust/frontend de produto e o empacotamento continuam fora deste escopo.

| Comando ou procedimento | Resultado e duração medida |
| --- | --- |
| `sh scripts/install-pre-commit.sh` e commits em repositório descartável | Passou em 4,863 s. Git 2.56.1 e Gitleaks 8.30.1 aceitaram o índice limpo, detectaram e redigiram o valor fictício preparado, ignoraram o valor apenas no diretório de trabalho e bloquearam falhas de whitespace e ausência do scanner. A instalação foi idempotente e preservou o hook e o caminho de hooks preexistentes. |
| Registro local e `git hook list --show-scope pre-commit` + `git hook run pre-commit` no checkout | Passou. O bloqueio de escrita em `.git/config` foi resolvido com autorização pontual. A instalação levou 0,731 s e o teste com índice vazio 0,943 s. |
| `sh scripts/quality-gate.sh <nível> -- <comando>` | Passou em 0,997 s nos quatro níveis. O runner preservou argumentos e código de falha do comando e detectou whitespace sem imprimir o trecho. A sintaxe dos scripts e a exigência de comando a partir do nível 2 passaram em 0,477 s. |
| `sh scripts/check-duplication.sh src` | jscpd 5.4.3 aceitou a referência e bloqueou um clone introduzido entre arquivos C# fictícios em 0,976 s. |
| `ast-grep run --lang js --pattern 'console.log($ARG)'` | ast-grep 0.51.3 encontrou o padrão no JavaScript sintético em 0,279 s. |
| `CARGO_NET_OFFLINE=true cargo mutants --list --file src/lib.rs` | Cargo Mutants 27.1.0 listou as mutações da função isolada em 0,278 s. O hash da fonte permaneceu igual. |
| `sh scripts/check-security.sh <regras-locais> <alvo>` | Semgrep CE 1.187.0 passou em 5,976 s com acesso pontual ao repositório de certificados do Windows. Retornou 0 na amostra limpa e 1 na ocorrência, aceitou um arquivo de regras local chamado `auto` e exibiu localização e regra sem trecho da fonte. No sandbox padrão, a CLI retornou `CertOpenSystemStore returned NULL`. [Falha de inicialização no Windows registrada pelo projeto](https://github.com/semgrep/semgrep/issues/11829) |
| `code.cmd --list-extensions --show-versions` e inicialização do servidor SonarQube for IDE | A listagem confirmou a extensão 6.4.0 em 0,350 s. O teste isolado via LSP falhou no H2 com o sandbox padrão. Com autorização pontual e armazenamento descartável, a inicialização respondeu em 3,194 s e o processo encerrou com código 0 em 8,735 s. Diagnósticos em arquivos no editor permanecem pendentes. |
| `uv --no-cache --offline python find` e validação estrutural com o interpretador selecionado | Passou em 0,370 s. Foram verificados seis perfis TOML, cinco cabeçalhos de skills, 28 links locais e whitespace de 20 arquivos. |

A revisão independente apontou exposição de linhas por `git diff --check`, interpretação de nomes locais do Semgrep como entradas remotas e saída excessiva do scanner. Os scripts foram ajustados e as verificações direcionadas incluíram esses cenários. O [guia](TESTING.md#antes-de-commitar) registra a ordem dos hooks quando outro hook modifica o índice. A execução em Linux, sem WSL disponível neste computador, permanece pendente.

## Referência Windows do legado

Verificação de 30/11/2026 no commit `f24058f6d0ad7dc9cf88d5fec426a8f8c98fc20f`, branch `migration-rust`. Cliente C#/Avalonia 11.3.12, versão 1.0.8, alvo `net10.0` e RID `win-x64`. Host Windows x64, build 10.0.26300, .NET SDK 10.0.404, MSBuild 18.9.15 e runtime 10.0.15.

Gate de nível 2 para a verificação local de integração do cliente desktop e nível 1 para o registro documental. O build usou os analisadores padrão do projeto. A revisão do diff se restringiu à documentação. A duplicação e as verificações de níveis 3 e 4 ficam fora do escopo desta compilação local, que preservou o código e as dependências. Os gates de Rust e frontend serão aplicáveis quando houver código do produto nesses componentes.

| Verificação | Duração | Resultado |
| --- | ---: | --- |
| `sh scripts/quality-gate.sh 2 -- dotnet.exe build OptiscalerClient.csproj -c Release` via Git Bash | 38,777 s (38,21 s no MSBuild) | Passou com código 0, nenhum erro e duas ocorrências de `NU1900`. O restore resolveu as dependências disponíveis localmente, mas a consulta de dados de vulnerabilidade ao índice do NuGet falhou. A auditoria pelo feed ficou inconclusiva. |
| `rg --files` para projetos, soluções e configurações de teste, seguido de `git grep` para SDKs, frameworks e alvos de teste | 0,063 s | Encontrou somente `OptiscalerClient.csproj`. O atributo `InternalsVisibleTo` menciona `Optiscaler-Client.Tests`, cuja suíte está ausente deste checkout. |
| `dotnet test OptiscalerClient.csproj -c Release --no-build --no-restore -v normal` | 0,665 s | Retornou 0 sem iniciar um executor de testes. Nenhum teste automatizado foi executado. |
| `Get-FileHash -Algorithm SHA256` e leitura da versão do artefato | 0,522 s | O executável registrou a versão `1.0.8+f24058f6d0ad7dc9cf88d5fec426a8f8c98fc20f`. |
| Executável Release com `OPTISCALER_CLIENT_APPDATA` apontando para um perfil vazio, sondagem com `Process.MainWindowHandle` e `CloseMainWindow()` | 14,977 s | Detectou janela após 4,384 s. A sondagem exigiu encerramento forçado após o timeout de fechamento. Nenhum log de crash foi criado. |
| Nova execução com perfil vazio, enumeração das janelas Win32 visíveis do processo e envio de `WM_CLOSE` às janelas habilitadas | 6,197 s | Passou. Detectou janela após 2,275 s, criou a configuração isolada e encerrou com código 0, sem logs de crash. |

Na validação inicial da documentação, 23 links locais e dois blocos PowerShell passaram em 0,151 s. A preparação de um índice temporário com os quatro documentos e a execução de `sh scripts/quality-gate.sh 1` passaram em 0,584 s. O `git hook run pre-commit` passou no mesmo índice em 0,626 s, sem achados do Gitleaks.

O executável está em `bin/Release/net10.0/win-x64/OptiscalerClient.exe`. Mantenha-o junto aos demais arquivos da saída de build. Os hashes identificam os binários desta execução.

| Arquivo | SHA-256 |
| --- | --- |
| `OptiscalerClient.exe` | `46650946F325429B6AF6EC6737910A78126BD495E4C9790D16F6A1C9103B079E` |
| `OptiscalerClient.dll` | `456A525BA883748B54BE8937CDC9557CC4AECD529B48D227B5E29C6B2CA45CC0` |

A sondagem verificou o ciclo de vida da janela com um perfil novo. A revisão visual, a navegação completa, os formatos restantes, o empacotamento e Linux seguem pendentes. [Procedimento para teste manual](TESTING.md#referência-do-legado) · [Caracterização posterior](#caracterização-experimental-dos-fluxos-críticos)

## Progresso da auditoria funcional

Auditoria documental de nível 1 sobre o código original `f24058f`, em 30/11/2026, com pontos de entrada e critérios de caracterização para Windows e Linux. [Índice dos blocos](legacy-audit/README.md) · [Mapa F01–F09](MIGRATION_MAP.md)

- **Ciclo desktop, interface e dados.** Rastreado do startup até a composição da janela, leitura e persistência de configurações, biblioteca e perfis, onboarding e integração de desktop.
- **Descoberta, hardware e metadados.** Rastreado do scan, adição manual e UI aos scanners, análise de binários, GPU, gamepad, capas e lista de compatibilidade.
- **Componentes, rede e distribuição.** Rastreado da seleção de versões e gestão de cache à aquisição e validação, proxy, aviso de atualização e receitas de publicação.
- **Instalação e ajustes por jogo.** Rastreados instalação, atualização, desinstalação, backup, recuperação e integrações experimentais. Revisão independente confirmou os caminhos críticos de manifesto, preservação de backup, persistência da biblioteca, ciclo de vida do cliente HTTP e critérios de integridade dos downloads. As descrições incorporam os ajustes de precisão.

Esta etapa de auditoria foi documental. A caracterização experimental subsequente cobre os cenários críticos de disco e biblioteca descritos abaixo. [Referência Windows](#referência-windows-do-legado) · [Pendências da auditoria](KNOWN_ISSUES.md#auditoria-funcional-do-legado)

| Verificação em Windows x64 | Resultado e duração medida |
| --- | --- |
| Serena `find_referencing_symbols` para `GameScannerService/ScanAllGamesAsync` | Confirmou `MainWindow.RunScanAsync` como chamador. 1,998 s. |
| `ast-grep run --lang csharp --pattern '$SERVICE.InstallOptiScaler($$$ARGS)' --json=stream Views` | Confirmou três chamadas nos handlers de rápida, Gerenciar e lote. 0,282 s. |
| Validador local com Python resolvido por `uv --no-cache --offline python find`, `git ls-tree -r --name-only f24058f` e `git show <commit>:<arquivo>` | Passou em 10,805 s após ajustar intervalos de linhas. Checou UTF-8, whitespace, IDs F01–F09, 108 links locais e 470 referências em 138 caminhos do commit. Os 127 arquivos C# constam no índice combinado dos blocos. |
| `sh scripts/quality-gate.sh 1` via Git Bash e `git hook run pre-commit` | Passaram em 0,590 s e 0,993 s, respectivamente. Os 11 documentos foram preparados em índice temporário com store de objetos isolado. Gitleaks sem achados. |
| `git diff --exit-code f24058f --` | Passou. A árvore rastreada segue igual à referência. |

O nível 1 cobriu os documentos da auditoria estática. Builds, testes do produto e benchmark ficaram fora daquela etapa.

## Caracterização experimental dos fluxos críticos

Em 30/11/2026, o gate de nível 3 caracterizou 16 cenários na DLL Release de referência, Windows x64, com dois ciclos de perfis descartáveis e revisão independente. O rollback após exceção, a preservação de originais durante atualização e a recuperação automática do manifesto local são referências de paridade. O manifesto externo pendente ficou sem recuperação no cenário de interrupção e a reinstalação corrompeu a cópia externa do original. A desinstalação parcial descartou backups. Busca e favoritos ativos provocaram perda de registros persistidos, e o reescaneamento descartou preferências do jogo redetectado. [Resultados, reprodução e lacunas](legacy-audit/EXPERIMENTS.md) · [Decisão 0003](decisions/0003-critical-legacy-parity.md)

## Próxima sessão

| Marco | Estado |
| --- | --- |
| M1 | ✅ Concluído. Matriz Windows e Linux x64 aprovada no GitHub Actions. |
| M2 | 🟡 **Importar o perfil e editar a biblioteca (F01, F05, F08)** passou no Desktop CI. Retomar a validação de seletores, Flatpak e durabilidade quando os ambientes estiverem disponíveis. |
| M3 | ⛔ Aguarda a aceitação das entregas técnicas de M2. |
| M4, M5, M6, M7, M8 | ⚪ Pendentes. |

Em 30/11/2026, `Execute M2` verificou o pré-requisito da segunda entrega. No Windows x64, `cargo nextest run --locked --offline --manifest-path src-tauri/Cargo.toml --features webview-smoke` passou com 10 testes em 3,97 s. O build de teste levou 11,59 s. A primeira execução de `npm.cmd run test:webview` excedeu o timeout de 30 s na abertura inicial dentro do sandbox. A repetição na sessão gráfica com autorização pontual passou nas oito aberturas em 7,92 s, incluindo IPC autorizado, recusa em janela sem grant e preservação da cópia. O host apresentou apenas o alvo Rust Windows MSVC e `wsl.exe --list --quiet` confirmou que o WSL não está instalado.

A matriz de M1 encerrou o pré-requisito da importação. Após o aceite da entrega corrente, a próxima entrega no roteiro é **Descobrir jogos e reconciliar a biblioteca (F02, F08)** e depende de nova autorização. [Aceite do M1](#aceite-do-m1) · [Roteiro](ROADMAP.md#entregas-após-autorização)

### Pré-requisitos de M3

O novo cliente expõe `get_library`, `get_profile`, `import_profile` e `change_library`. O aceite da importação e edição da biblioteca e as cinco entregas seguintes de M2 precedem M3. `rustup target list --installed` mostrou apenas `x86_64-pc-windows-msvc` e `wsl.exe --list --quiet` confirmou que o WSL segue indisponível. A matriz F01–F09 e os 16 cenários de regressão no novo cliente aguardam as entregas de M2. [Mapa de paridade](MIGRATION_MAP.md) · [Roteiro](ROADMAP.md#entregas-após-autorização)

As lacunas da referência funcional incluem startup completo, ações de instalação pelas janelas, demais fontes de descoberta e comportamento Linux. Caracterizá-las com fixtures descartáveis no fluxo correspondente. As pendências de infraestrutura incluem um diagnóstico local do SonarQube for IDE no editor e a execução dos scripts em ambiente Linux. [Cenários de paridade](MIGRATION_MAP.md) · [Pendências conhecidas](KNOWN_ISSUES.md)
