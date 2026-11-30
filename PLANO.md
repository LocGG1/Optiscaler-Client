# Plano de desenvolvimento — OptiScaler Client

> **Etapa atual — M1, validação multiplataforma.**
>
> A validação Linux x64 do M1 passou também no commit `1edca5e`. No Windows, a leitura de controle do Node interrompeu a suíte antes da verificação de acesso negado por IPC. O cenário passou localmente com a verificação direta pelo cliente e aguarda confirmação no CI. Cada comando `Execute Mx` autoriza somente o marco indicado. [Estado e evidências](docs/PROJECT_STATE.md#windows-no-ci) · [Desktop CI](https://github.com/LocGG1/Optiscaler-Client/actions/runs/46477695718)

## M1 — Primeira implementação em Rust 🟡
Criar a base do novo aplicativo em Rust, Tauri 2, React e TypeScript e carregar a biblioteca de jogos sem modificar seus dados. **Validação Linux concluída. Revalidação do smoke Windows no CI pendente.**

<details>
<summary>Visualizar prompt completo</summary>

**Modelo recomendado:** Sol High.

Consulte `AGENTS.md`, `docs/PROJECT_STATE.md`, `docs/ROADMAP.md` e as decisões arquiteturais pertinentes. A primeira entrega (F01/F08) já foi implementada; não a refaça. Preserve a estrutura Rust/Tauri/React/TypeScript, a leitura de uma cópia de `games.json`, os IDs, a ordem dos dados, os filtros de exibição e a integridade do arquivo. Respeite o contrato IPC e a recusa de comandos por janelas sem permissão. Reutilize as fixtures e os testes existentes. O relatório anterior registra 10 testes Rust, 5 testes frontend, 8 cenários WebView2 e cobertura de 98,80% do leitor. Consulte o estado atual para conferir essas evidências e sua validade, sem repetir verificações que continuam válidas.

Na retomada autorizada, execute as pendências e corrija regressões comprovadas. Acompanhe o Desktop CI em `migration-rust` e registre o SHA e os resultados do build nativo Linux, dos cenários WebKitGTK, dos testes Unix e da mutação das flags de abertura. Preserve o C#/Avalonia e use dados descartáveis. O início de M2 depende da evidência Linux e de autorização específica. Aplique as regras comuns ao final deste arquivo. [Critério de aceite](docs/TESTING.md#ci-desktop)

</details>

## M2 — Migração das funcionalidades restantes ⛔
Migrar o restante do cliente C# para Rust: gerenciamento da biblioteca, descoberta de jogos e hardware, componentes, downloads, configurações, instalação, backups, recuperação e demais recursos do roteiro. Corrigir os bugs confirmados, sem perder funcionalidades corretas.

<details>
<summary>Visualizar prompt completo</summary>

**Modelo recomendado:** Sol High. Astra High somente com autorização explícita para uma decisão excepcionalmente complexa.

Consulte `AGENTS.md`, `docs/PROJECT_STATE.md`, `docs/ROADMAP.md`, `docs/MIGRATION_MAP.md`, `docs/FEATURES.md` e apenas os ADRs, experimentos e arquivos pertinentes à próxima entrega técnica. Autorizo a migração das funcionalidades restantes, conforme as seis entregas técnicas posteriores à primeira, já definidas no roteiro. A numeração M1–M8 deste plano é de fases gerais e não substitui a numeração das entregas técnicas do ROADMAP.

Execute **uma entrega técnica por solicitação**, na ordem aprovada. `Execute M2` inicia ou retoma a primeira entrega técnica pendente elegível; `Continue M2` retoma uma entrega interrompida ou, se a anterior foi aprovada dentro do escopo aplicável, inicia a próxima elegível. Não tente implementar todo o restante da migração em uma única sessão. Ao finalizar uma entrega técnica, pare, informe o que foi concluído e qual será a próxima, mantendo M2 em andamento até concluir o escopo inteiro. Se houver pré-requisito obrigatório bloqueado, documente-o e não o ignore. Não transforme validações Linux indisponíveis em aprovações; somente avance se o roteiro permitir e registre a pendência.

Requisitos permanentes desta fase:

- Migrar integralmente a lógica de negócio e as operações privilegiadas do cliente para Rust. Tauri 2 fará a integração desktop/IPC; React e TypeScript cuidarão da apresentação e da lógica estritamente visual. O novo cliente não dependerá do runtime C#/.NET; preserve o código legado no repositório como referência, sem removê-lo ou modificá-lo sem autorização.
- Preservar todas as funcionalidades corretas F01–F09, inclusive as integrações e particularidades de Windows/Linux documentadas. Use o mapa de paridade para garantir que nenhuma função seja esquecida. Não invente comportamentos que não estejam definidos.
- Corrigir a persistência da biblioteca: separar a coleção completa dos filtros visuais; preservar registros, favoritos, ocultação, ordem, preferências e demais metadados conforme os contratos aprovados. Testar reescaneamento, adição, remoção, filtros ativos e dados legados.
- Implementar instalação, atualização, desinstalação e recuperação de acordo com a arquitetura transacional aprovada. Preservar os backups originais e os INIs editados quando aplicável; assegurar rollback, retomada após interrupção, reconciliação de manifestos históricos, restauração parcial segura e repetibilidade. Não excluir backups ainda necessários nem sobrescrevê-los com arquivos substitutos. Reproduzir os 16 cenários de referência nas entregas pertinentes e preservar os comportamentos corretos já demonstrados pelo legado.
- Tratar credenciais com armazenamento seguro do sistema operacional conforme a arquitetura aprovada, incluindo migração segura de dados legados. Não registrar senhas, tokens ou segredos. Implementar downloads, cache, validação de integridade e cliente HTTP conforme os contratos aprovados; documentar riscos de componentes sem mecanismos confiáveis de integridade.
- Preservar os limites entre módulos, contratos IPC e permissões mínimas. Validar entradas, caminhos, operações de arquivos, erros e recursos externos; respeitar proteções de jogos e anti-cheat, sem criar mecanismos para contorná-las.
- Manter a base multiplataforma desde agora: separar adaptações específicas de Windows, Linux, Wine, Proton, Lutris e demais integrações previstas. Priorizar testes reais no Windows onde houver ambiente disponível e registrar os testes nativos Linux ainda necessários. Não alegar suporte confirmado apenas porque o código compila.
- Fixar versões estáveis e compatíveis de dependências nas entregas que as introduzirem, preservar lockfiles e justificar inclusões. Priorizar Rust idiomático, módulos coesos, tratamento de erros, simplicidade e desempenho; não introduzir abstrações ou dependências sem necessidade.
- Implementar a interface funcional necessária para exercitar os recursos, sem realizar o redesign final. Criar testes automatizados de paridade, regressão, falha, recuperação e segurança conforme o risco. Validar execução real quando pertinente. Usar arquivos, diretórios e perfis descartáveis, nunca jogos ou credenciais reais sem autorização.

Atualize incrementalmente a documentação persistente, o mapa de paridade, as pendências e os checkpoints. Registre o identificador e o nome real da entrega técnica atual. Ao encerrar cada sessão, relate arquivos alterados, testes, durações, resultados, limitações, próxima entrega e uso do Codex. Não inicie M3 nem novas funcionalidades ou redesign. Aplique as regras comuns.

</details>

## M3 — Paridade funcional com o original ⛔
Conferir se o novo cliente oferece todas as funcionalidades corretas do programa original e se os bugs confirmados foram corrigidos, usando testes reais e comparações verificáveis.

<details>
<summary>Visualizar prompt completo</summary>

**Modelo recomendado:** Sol High.

Consulte o estado do projeto, o mapa de paridade F01–F09, o roteiro, os critérios de aceitação e as evidências das entregas de M2. Verifique os pré-requisitos antes de avançar. Não repita a auditoria integral do C#; utilize a referência `f24058f` e as evidências existentes, abrindo código legado pontualmente quando necessário.

Construa e execute a matriz de paridade funcional, incluindo os fluxos completos pela interface, descoberta de jogos e hardware, integrações, biblioteca, configurações, componentes, downloads, atualizações, instalação, desinstalação, backups, recuperação e demais funcionalidades documentadas. Compare entradas, resultados, persistência, efeitos colaterais e mensagens de erro onde relevantes. Preserve dados e formatos legados conforme os ADRs. Use os 16 cenários experimentais como regressões: comportamentos corretos devem permanecer e comportamentos defeituosos devem apresentar a correção esperada. Inclua casos normais, limites e falhas críticas com fixtures e perfis isolados.

Classifique cada requisito como aprovado com evidência, falha, bloqueado ou pendente de ambiente. Corrija regressões e lacunas dentro do escopo da paridade, com testes que reproduzam o problema antes da correção quando viável. Faça revisão independente dos pontos críticos. Não aceite ausência de teste como prova de equivalência. Mantenha explícitas as verificações Linux encaminhadas ao M4; não declare paridade multiplataforma completa antes dessas verificações. Não inicie funcionalidades novas nem redesign. Atualize o mapa F01–F09, as evidências, o estado do projeto e o status do marco. Aplique as regras comuns.

</details>

## M4 — Compatibilidade Windows e Linux ⚪
Testar o novo programa nos dois sistemas, incluindo Steam, Wine, Proton, Lutris e outras integrações previstas, e corrigir diferenças de comportamento antes de declarar suporte completo.

<details>
<summary>Visualizar prompt completo</summary>

**Modelo recomendado:** Sol High.

Consulte os ADRs multiplataforma, os critérios de aceitação do roteiro, o estado do projeto e as pendências Linux acumuladas. Preserve o núcleo compartilhado em Rust e limite as adaptações aos pontos de integração necessários. Valide builds, inicialização, encerramento e testes nativos em Windows e Linux. Execute testes de interface em WebView2 e WebKitGTK; valide as flags Unix de abertura, permissões, caminhos, links simbólicos, sensibilidade a maiúsculas/minúsculas e diferenças de sistema de arquivos quando relevantes. Verifique detecção de launchers, prefixos Wine/Proton, Lutris e demais integrações realmente suportadas no legado e na arquitetura, usando ambientes isolados e fixtures.

Valide instalação, recuperação, backups, persistência, credenciais e cache nos sistemas suportados, incluindo cenários de falha. Utilize CI multiplataforma (por exemplo, GitHub Actions), VM ou ambiente Linux real quando disponível e autorizado; não instale ferramentas no sistema, faça push ou publique artefatos remotamente sem autorização. Se não houver ambiente Linux, prepare as verificações reproduzíveis e explique o que o usuário precisa autorizar ou disponibilizar. Não simule evidências de testes nativos.

Corrija incompatibilidades comprovadas, execute regressões pertinentes no Windows e registre a matriz de sistemas/ambientes efetivamente testados. Defina com evidência o suporte disponível, sem prometer todas as distribuições Linux. Reavalie as pendências multiplataforma de M1–M3 e só encerre os gates obrigatórios após sua aprovação. Não avance para M5 se houver pré-requisitos impeditivos. Aplique as regras comuns.

</details>

## M5 — Novas funcionalidades ⚪
Planejar e implementar os novos recursos que o usuário escolher, melhorando a experiência do OptiScaler Client sem comprometer o funcionamento da migração.

<details>
<summary>Visualizar prompt completo</summary>

**Modelo recomendado:** Sol High; Sol Medium para organizar requisitos simples.

Consulte o estado do projeto, a arquitetura e os resultados da paridade. As novas funcionalidades ainda não foram especificadas pelo usuário. A primeira execução deste marco deve levantar e registrar as funcionalidades desejadas, seus objetivos, impacto, riscos, dependências, requisitos de compatibilidade e critérios de aceitação. Pode sugerir melhorias fundamentadas em problemas ou limitações comprovados, mas não invente requisitos nem implemente sugestões sem aprovação.

Apresente um plano de implementação incremental em linguagem acessível. Aguarde a aprovação das funcionalidades e da ordem antes de escrever código. Depois de aprovadas, registre as especificações em documentação persistente e execute apenas o próximo conjunto de mudanças autorizado. Preserve os contratos e funcionalidades existentes; avalie segurança, compatibilidade de dados, desempenho e impacto na interface. Não introduza dependências desnecessárias ou recursos que comprometam proteções de jogos e anti-cheat. Crie testes de aceitação e regressão, aplique os Quality Gates pertinentes e faça revisão independente conforme o risco.

Ao concluir cada conjunto autorizado, demonstre o funcionamento, registre limitações e atualize o progresso. Se o usuário decidir que não deseja novos recursos, registre explicitamente essa decisão em vez de inventar trabalho. Não inicie M6 sem autorização. Aplique as regras comuns.

</details>

## M6 — Redesign da interface ⚪
Redesenhar completamente a aparência e a experiência do aplicativo com base nas referências visuais fornecidas pelo usuário, preservando as funcionalidades e o desempenho.

<details>
<summary>Visualizar prompt completo</summary>

**Modelo recomendado:** Sol High; revisão visual com referências reais.

Consulte a arquitetura desktop, a interface atual, os fluxos funcionais validados e os requisitos das novas funcionalidades aprovadas. O design final ainda não foi definido. Solicite as referências visuais, preferências e restrições do usuário quando necessárias. Não invente o estilo final nem inicie o redesign completo sem aprovação.

Na primeira execução, proponha uma estrutura de navegação, telas, hierarquia visual, componentes, estados de carregamento, vazio, erro, sucesso e recuperação. Defina o sistema visual (tipografia, cores, espaçamentos, temas e componentes) a partir das referências e apresente conceitos ou protótipos para aprovação, quando houver ferramentas adequadas. Evite copiar indevidamente identidade, ativos ou marcas de terceiros. Preserve a legibilidade, acessibilidade por teclado, foco, contraste, escalonamento DPI e comportamento em diferentes tamanhos de janela.

Após aprovação, implemente o redesign incrementalmente em React/TypeScript, mantendo a lógica de negócio e operações privilegiadas no Rust. Evite reescrever o backend para mudanças puramente visuais. Garanta que ações importantes, progresso, erros, backups e recuperação estejam claros ao usuário. Mantenha as permissões IPC, segurança e contratos já validados. Justifique dependências visuais e evite animações ou efeitos com custo desnecessário.

Valide os fluxos existentes, estados de interface e regressões visuais/funcionais no Windows e Linux conforme ambientes disponíveis. Forneça evidências visuais e procedimentos para avaliação manual. Só conclua a etapa após aprovação do design e dos critérios funcionais, mantendo explicitamente as limitações. Não inicie M7 sem autorização. Aplique as regras comuns.

</details>

## M7 — Otimização de desempenho ⚪
Medir e melhorar o tempo de abertura, consumo de memória e CPU, fluidez da interface e velocidade das operações, priorizando ganhos reais e estabilidade.

<details>
<summary>Visualizar prompt completo</summary>

**Modelo recomendado:** Sol High.

Consulte os requisitos, os relatórios anteriores e as hipóteses de gargalos registradas. Estabeleça uma linha de base reproduzível usando builds Release, datasets descartáveis e condições documentadas. Compare, quando possível, o cliente legado com o novo em cargas equivalentes. Meça inicialização fria/quente, uso de memória incluindo processos WebView, CPU em repouso e durante operações, latência e fluidez da interface, busca, varredura de jogos, carregamento de capas, cache, downloads e I/O de instalação/backup quando pertinentes. Diferencie resultados medidos de hipóteses.

Priorize os gargalos comprovados. Proponha metas realistas a partir das medições, sem prometer ganhos ou limites arbitrários. Otimize pontualmente a organização de dados, alocações, I/O, concorrência, cache e renderização quando houver benefício mensurável. Evite paralelismo excessivo, consumo ocioso, abstrações desnecessárias e micro-otimizações sem evidência. Não sacrifique segurança, integridade de arquivos, recuperação, acessibilidade, clareza do código ou compatibilidade para melhorar benchmarks.

Execute testes de regressão e compare antes/depois em condições equivalentes, registrando hardware, sistema, configuração, amostras, limitações e variação. Utilize ferramentas de profiling e benchmark já disponíveis; não instale novas sem necessidade e autorização. Faça revisão das alterações de risco elevado. Registre ganhos comprovados, regressões e otimizações descartadas. Não inicie M8 sem autorização. Aplique as regras comuns.

</details>

## M8 — Testes finais e distribuição ⚪
Realizar a revisão final de segurança e qualidade, testar a versão completa nos sistemas suportados e preparar instaladores e documentação para publicação.

<details>
<summary>Visualizar prompt completo</summary>

**Modelo recomendado:** Sol High; Astra somente com autorização para revisão excepcional.

Consulte a matriz de paridade, o estado dos marcos anteriores, os ADRs, as evidências de compatibilidade e desempenho e as pendências. Verifique se todos os requisitos obrigatórios estão atendidos ou se há bloqueios que impedem uma release. Não declare uma versão final estável com gates obrigatórios abertos.

Execute o Quality Gate de release (nível 4), com validações abrangentes proporcionais ao produto: testes Rust/frontend, integração desktop, fluxos críticos, instalação/atualização/desinstalação/recuperação, compatibilidade de dados, regressões Windows/Linux, verificações de segurança, dependências, vulnerabilidades, licenças, segredos e desempenho. Inclua revisão independente dos pontos críticos: permissões IPC, caminhos, links, credenciais, downloads, integridade, arquivos compactados quando aplicável, operações destrutivas, backups, rollback e recuperação. Use as ferramentas existentes conforme suas capacidades e registre lacunas de cobertura; não suprima avisos sem justificativa técnica.

Confirme obrigações de licença do projeto original GPL-3.0 conforme os arquivos de licença efetivamente presentes e as dependências usadas. Preserve atribuições, avisos e disponibilização do código-fonte conforme aplicável. Revise a documentação e a distinção do fork em relação ao projeto original.

Prepare builds Release reproduzíveis, lockfiles, pacotes e instaladores adequados às plataformas efetivamente suportadas, notas de versão, hashes, instruções de instalação, migração, backup e recuperação. Teste instalação limpa, atualização de versões suportadas, inicialização, desinstalação e preservação de dados em ambientes descartáveis. Trate assinatura de código e publicação de forma explícita; não invente certificados nem exponha chaves. Não faça push, crie releases remotas ou publique sem autorização separada do usuário.

Apresente a avaliação final com evidências, limitações, riscos residuais, caminhos dos artefatos e condições de liberação. Só marque como concluídas as atividades verificadas. A publicação efetiva depende de autorização explícita. Aplique as regras comuns.

</details>

---

## Regras comuns de execução

<details>
<summary>Visualizar regras permanentes do plano</summary>

### Contexto e prioridades do usuário

O objetivo é evoluir o fork do OptiScaler Client para um produto profissional: backend integral em Rust, desktop Tauri 2, interface React/TypeScript; preservar as funcionalidades corretas, corrigir bugs comprovados, manter Windows e Linux, adicionar recursos escolhidos pelo usuário e redesenhar a interface com suas referências. Priorizar segurança, estabilidade, desempenho, baixo consumo de recursos, qualidade idiomática, simplicidade e manutenção. Tempo e tokens são importantes, mas não justificam sacrificar correção ou testes necessários.

Preserve as ferramentas de desenvolvimento e as configurações de segurança do ambiente local. Reaproveite a preparação, a auditoria estática do legado, os experimentos de 16 cenários e a arquitetura F01–F09 enquanto as evidências continuarem aplicáveis.

### Comandos e escopo

- `Execute M2` (ou outro Mx): localizar e executar o prompt do marco indicado, respeitando pré-requisitos e a autorização específica.
- `Continue M2`: retomar o checkpoint ou iniciar a próxima entrega técnica elegível dentro do mesmo marco. Para outros marcos, retomar somente o trabalho autorizado.
- `Mostre o progresso`: apresentar apenas a lista de M1–M8 com os estados reais, sem executar nada.
- `Explique M2`: resumir a etapa ou a próxima entrega técnica sem executar nada.

A numeração do PLANO não substitui a numeração do ROADMAP. O `ROADMAP.md` e os ADRs são as referências técnicas aprovadas; `PROJECT_STATE.md` registra evidências e checkpoints. Este plano consolida a estratégia, preferências e prompts de execução. Se houver divergência material, não altere silenciosamente os requisitos ou invente detalhes: registre o conflito e solicite a decisão necessária. M2 contém seis entregas técnicas restantes; avance uma por comando. M5 e M6 exigem definição/aprovação de requisitos antes de implementar. Não avance automaticamente para outro marco.

### Referências técnicas e critérios de avanço

- **M1 e entrada de M2.** O leitor de cópias de `games.json` (F01/F08) passou no build nativo, na suíte WebKitGTK, nas fixtures Unix de link simbólico e FIFO e na mutação das flags de abertura em Ubuntu x64. Confirme o smoke Windows no CI com a correção local e aguarde autorização específica para **Importar o perfil e editar a biblioteca (F01, F05, F08)**. A entrega usa o contrato de perfil nativo com escritor único, importação por cópia e cofre do SO. [Roteiro](docs/ROADMAP.md#entregas-após-autorização) · [Estado e evidências](docs/PROJECT_STATE.md#entrega-1--biblioteca-em-leitura) · [ADR 0006](docs/decisions/0006-data-compatibility.md#perfil-nativo-e-importação) · [ADR 0007](docs/decisions/0007-read-only-library.md)
- **Aceitação por entrega.** Confira os critérios por plataforma e pelos IDs F01–F09. Ao ampliar o IPC, compare handlers, manifesto e grants e teste a resposta autorizada e a recusa real em uma WebView sem permissão. Use LIB-01–LIB-06 e I01–I10 nas entregas correspondentes. M3 consolida a paridade e M4 trata a validação nativa acumulada, mantendo abertas as pendências obrigatórias até obter evidência. [Mapa de migração](docs/MIGRATION_MAP.md) · [ADR 0003](docs/decisions/0003-critical-legacy-parity.md) · [ADR 0004](docs/decisions/0004-desktop-boundaries.md#dependências-diretas-por-necessidade) · [ADR 0005](docs/decisions/0005-install-recovery.md#critérios-de-saída)
- **Distribuição.** A última entrega técnica segue os critérios de experiência e empacotamento do roteiro e depende da aceitação dos fluxos anteriores nos alvos pertinentes. O gate de nível 4 detalhado em M8 é obrigatório para distribuição e cobre os alvos publicados, incluindo Linux ARM64 e as permissões próprias do bundle Flatpak e da receita Flathub. A eventual troca de distribuição exige decisão específica com evidência de paridade. Para a revisão de licença, o projeto identifica o cliente como GPL-3.0-or-later. [Roteiro](docs/ROADMAP.md#entregas-após-autorização) · [Matriz de qualidade](docs/TESTING.md#seleção-do-nível) · [Aviso de licença](README.md) · [Licença](LICENSE)

### Qualidade e segurança

Siga AGENTS.md e os Quality Gates existentes: nível 1 para mudanças documentais/simples, nível 2 para funcionalidades comuns, nível 3 para operações e decisões críticas, nível 4 para release, conforme o procedimento vigente. Não rebaixe o risco apenas para economizar tokens. Use as ferramentas pertinentes já configuradas, incluindo Gitleaks no pre-commit, testes, análise estática, revisão, cobertura e mutação quando cabíveis. Não suprima falhas, não invente métricas, não alegue que testes ausentes passaram. Faça revisão independente quando o risco exigir. Preserve os hooks, o código legado, os dados reais e as restrições de sandbox. Não faça push sem autorização.

### Eficiência e continuidade

Modelo principal recomendado para desenvolvimento: Sol High; Sol Medium para documentação ou tarefas simples. Astra apenas quando explicitamente autorizado, sem herança para subagentes. Respeite a configuração global: subagentes genéricos Sol Medium, perfis especializados com modelo/esforço configurados, até dois subagentes simultâneos além do principal conforme configuração efetiva, sem delegação recursiva por instrução. Delegue somente quando houver ganho real; contexto isolado/direcionado, Serena e ast-grep para localizar código e Context7 apenas quando necessário. Reaproveite resultados válidos, evite leituras e builds redundantes, resuma logs e não paralelize tarefas pesadas desnecessariamente. Preserve evidências completas localmente quando necessário.

Registre checkpoints durante tarefas extensas no `PROJECT_STATE.md`, com etapa, entrega técnica, arquivos, decisões, testes executados, resultados, pendências e ação exata para retomada. Atualize o indicador de cada Mx neste arquivo de acordo com evidências: ✅ concluído, 🟡 parcial/em andamento, ➡️ próximo, ⚪ pendente, ⛔ bloqueado. Não considere Windows validado como equivalente a Linux validado. Se houver divergência entre o estado e os arquivos, verifique o trabalho parcial antes de continuar. Mantenha os prompts recolhidos na prévia Markdown e o texto visível enxuto.

Ao encerrar, informe brevemente o resultado, os testes e limitações, o próximo passo e o relatório automático de uso do Codex via infraestrutura existente. Não leia logs JSONL inteiros no modelo, não conte raciocínio duas vezes nem atribua a variação da cota compartilhada exclusivamente à tarefa. Informe métricas indisponíveis como tal; não gaste uma sessão corrigindo o monitoramento sem autorização.

</details>
