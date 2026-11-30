# Testes e evidências

## Seleção do nível

Ao receber uma alteração, identifique o objetivo, as linguagens e os pontos de entrada afetados. Aplique o maior nível acionado pelos critérios abaixo e reavalie quando o escopo mudar. Uma alteração pequena em um fluxo crítico aciona o nível 3. As verificações dos níveis anteriores se acumulam quando aplicáveis.

| Nível | Critério | Evidência obrigatória quando aplicável |
| --- | --- | --- |
| 1 — Alteração pequena | Mudança localizada, de baixo risco e com efeito delimitado. | Formatação, análise estática da linguagem e testes do comportamento afetado. Para documentação e configuração, verifique whitespace, links locais e sintaxe dos formatos alterados. |
| 2 — Funcionalidade | Fluxo funcional concluído ou mudança que cruza componentes com contratos conhecidos. | Integração e regressão, Nextest no recorte Rust, detecção de duplicação com jscpd no escopo alterado e revisão do diff. |
| 3 — Alteração crítica | Fronteiras de confiança, privilégios, credenciais, dependências sensíveis, persistência, operações destrutivas, recuperação, compatibilidade de dados ou alto impacto. | LLVM-COV para os fluxos Rust afetados, Cargo Mutants direcionado, Semgrep e outras verificações defensivas pertinentes, testes de falha, recuperação e limites, ampliação aos dependentes expostos e revisão independente por subagente especializado. |
| 4 — Release | Validação para distribuição. | Validação completa, auditoria de dependências, vulnerabilidades e licenças, segurança, integração, regressão, compatibilidade, desempenho com referência comparável, testes nas plataformas de distribuição, empacotamento e revisão dos critérios de aceitação. |

Falha de uma verificação obrigatória, ferramenta necessária ausente ou evidência obrigatória pendente bloqueia a aprovação. Use **não aplicável** quando a linguagem, o fluxo ou o risco não acionar a verificação. Use **não executado** quando uma verificação aplicável ficar pendente e registre seu efeito na aprovação. Obtenha revisão independente para mudanças complexas ou críticas.

## Execução local

Os scripts são POSIX. Use Git Bash no Windows ou `sh` no Linux. No PowerShell, continue usando `npm.cmd` quando o projeto tiver verificações frontend.

```sh
sh scripts/quality-gate.sh 1
sh scripts/quality-gate.sh 2 -- sh scripts/check-duplication.sh caminho/do/componente
sh scripts/check-security.sh caminho/das/regras-locais.yml caminho/do/componente
```

`quality-gate.sh` recebe o nível já selecionado, verifica whitespace das alterações preparadas e das modificações rastreadas fora do índice. Os níveis 2 a 4 exigem um comando ou suíte após `--`. O script propaga o código de erro e omite trechos de arquivos na saída de whitespace. Verifique arquivos novos fora do índice com o analisador pertinente. Registre as demais evidências da matriz, incluindo revisão, plataformas e testes manuais quando aplicáveis. O código de saída cobre as verificações executadas.

`check-duplication.sh` recebe diretórios ou arquivos de fonte e usa jscpd 5 para detectar clones novos em relação a `HEAD`. Use `JSCPD_BASELINE_REF` para comparar com outro commit já disponível no checkout. Execute a partir da raiz do repositório e inclua as fontes relacionadas no escopo para que a comparação capture os clones entre arquivos. Investigue cada clone novo e o impacto de manutenção.

`check-security.sh` recebe arquivo ou diretório de regras locais revisadas e os caminhos afetados. O Semgrep Community Edition roda com métricas desligadas e exibe localizações sem trechos da fonte. Confira o total de arquivos analisados e use mensagens de regra que preservem valores sensíveis. Cubra em revisão os fluxos críticos fora do alcance das regras. Restrinja ambos os escopos a fontes próprias e exclua artefatos gerados, caches, dependências de terceiros e diretórios de build quando aplicável.

### Antes de commitar

```sh
sh scripts/install-pre-commit.sh
git hook list pre-commit
git hook run pre-commit
```

O instalador registra `optiscaler-pre-commit` na configuração Git local e preserva os outros hooks. Execute-o uma vez por clone com uma versão do Git que ofereça hooks via configuração. A execução normal de `git commit` chama o hook registrado, que verifica whitespace do índice e usa `gitleaks git --staged --redact=100 --no-banner`. Qualquer falha do hook bloqueia o commit. Conclua também as verificações obrigatórias do nível selecionado antes de commitar. Use a execução manual acima para validar o conjunto de hooks registrado. Se o Git local não oferecer essa integração, registre o bloqueio de instalação e execute `git diff --cached --check` e o comando Gitleaks acima antes de qualquer commit.

O Git executa o hook tradicional de pre-commit após os hooks registrados por configuração. Se um hook tradicional alterar ou reestagiar arquivos, execute o mesmo comando Gitleaks após essa alteração, dentro desse hook. [Ordem de execução do Git](https://git-scm.com/docs/git-hook#_subcommands)

Ao encadear uma suíte obrigatória e o commit na mesma linha de shell, use `&&` para que uma falha da suíte também impeça o commit.

### Economia de execução

- Use Serena para pontos de entrada e referências, ast-grep para padrões estruturais como `ast-grep run --lang csharp --pattern '<padrão>' <caminho>` e Context7 quando for necessário confirmar um contrato de biblioteca.
- Use diagnósticos locais do SonarQube for IDE quando estiverem acessíveis no editor. Confirme a evidência antes de citá-la e execute Clippy quando sua cobertura for necessária. A presença da extensão comprova somente a disponibilidade no editor.
- Selecione verificações pela linguagem e pelo risco. Reaproveite evidências somente com código, dependências, configuração e escopo compatíveis. Reutilize caches de compilação, mantenha em sequência Clippy, cobertura, mutação e builds que disputem os mesmos recursos e só paralelize com benefício concreto.
- Prefira saídas resumidas com o necessário ao diagnóstico. Preserve a profundidade de análises importantes e mantenha segredos, dados pessoais e saídas com valores sensíveis fora de relatórios e fixtures.

## Referência do legado

O build Release e a sondagem de abertura e fechamento no Windows x64 têm evidência registrada. Para reproduzir a compilação e iniciar a inspeção manual com um perfil descartável, execute na raiz do checkout. [Resultados da referência Windows](PROJECT_STATE.md#referência-windows-do-legado) · [Instruções do projeto](../README.md#clone--run) · [workflow de release](../.github/workflows/release.yml)

```powershell
dotnet build OptiscalerClient.csproj -c Release
```

```powershell
$legacyExe = Get-Item -LiteralPath 'bin\Release\net10.0\win-x64\OptiscalerClient.exe'
$legacyProfile = Join-Path (Get-Location).Path ('artifacts\legacy-baseline\manual-' + [Guid]::NewGuid().ToString('N'))
$previousLegacyProfile = $env:OPTISCALER_CLIENT_APPDATA
try {
    $env:OPTISCALER_CLIENT_APPDATA = $legacyProfile
    Start-Process -FilePath $legacyExe.FullName -WorkingDirectory $legacyExe.DirectoryName -Wait
}
finally {
    $env:OPTISCALER_CLIENT_APPDATA = $previousLegacyProfile
}
```

- Registre o commit, SO, arquitetura, versão do SDK e cenário. Na execução manual, confirme inicialização, navegação e o fluxo alterado com um perfil de teste.
- Use jogos fictícios e cópias descartáveis de dados. Para instalação e desinstalação, compare nomes, hashes e conteúdo antes e depois. Inclua falha parcial, cancelamento e nova tentativa onde o comportamento permitir.
- Use a matriz do [mapa de migração](MIGRATION_MAP.md) para escolher plataformas. Valide empacotamento Windows e Linux nos alvos afetados, incluindo x64 e ARM64 quando fizerem parte do escopo. Um compile não comprova execução nem empacotamento.

## Verificações do projeto Rust e frontend

A [primeira entrega](../desktop/README.md#testes) tem testes Rust, frontend e um teste de WebView que exercita o binário por meio da feature `webview-smoke`. Execute Rust em `desktop/src-tauri` ou indique seu manifesto a partir de `desktop`. Use `--no-default-features` para cobertura e mutação direcionadas ao leitor. Use `--features webview-smoke` para validar IPC e ACL na janela real com diretórios descartáveis.

| Objetivo | Verificação aplicável |
| --- | --- |
| Formatação e lints | `cargo fmt --all --check` e `cargo clippy -p <pacote> --all-targets -- -D warnings`. Amplie ao workspace em releases e use as combinações de features suportadas pelo projeto. |
| Testes Rust | `cargo nextest run -p <pacote>` e `cargo test -p <pacote> --doc` quando houver exemplos testáveis. Amplie a dependentes conforme impacto e ao workspace em releases. |
| Cobertura e mutação | `cargo llvm-cov nextest -p <pacote>` para lacunas de cobertura e `cargo mutants --file <arquivo-crítico>` para mutação direcionada. Use a cópia temporária padrão do Cargo Mutants. Investigue mutantes sobreviventes relevantes e falhas da linha de base. |
| Dependências Rust | `cargo audit` com base atualizada e `cargo deny check` com a política de fontes, licenças e dependências do repositório, ambos após mudanças relevantes de dependências e antes de releases. Use `cargo machete` para investigar dependências possivelmente sem uso e confirme cada caso antes de removê-las. |
| Frontend | Execute `npm.cmd run lint`, `npm.cmd test` e `npm.cmd run build` em `desktop`. O build inclui a verificação de tipos. Use `npm.cmd run test:webview` para validar IPC, navegação e integração desktop. |

## CI desktop

O [workflow Desktop CI](../.github/workflows/desktop-ci.yml) usa Windows Server 2025 x64 e Ubuntu 24.04 x64. Executa em pushes para `migration-rust` e em pull requests para essa branch quando o diff afeta o desktop, os ícones usados pelo Tauri, os scripts ou o próprio workflow. A concorrência cancela execuções anteriores da mesma referência. Para pushes, o diff parte do ancestral mais recente com CI aprovado ou do ancestral comum com a branch padrão. Isso mantém no próximo gate as alterações dos pushes cancelados ou com falha. Para pull requests, a comparação usa o commit base do evento. Reexecute jobs pela página do run se houver uma falha transitória.

Os jobs reutilizam os pacotes npm pela chave do lockfile e o cache Rust por imagem, toolchain e manifestos. A matriz gera os assets Vite, compila o binário nativo com `webview-smoke` e executa Nextest e o smoke. Linux roda WebKitGTK com Xvfb e uma sessão D-Bus. ESLint, testes Node, whitespace, Gitleaks, jscpd e Semgrep rodam uma vez no Linux. Alterações no leitor, nos testes Rust ou no workflow também executam LLVM-COV e a mutação Unix. Alterações nos manifestos, lockfiles, política Rust ou workflow acionam npm audit, Cargo Audit e Cargo Deny.

Para aceitar o M1 em Linux, registre o link da execução e o SHA testado. Confirme o build nativo, as oito aberturas WebKitGTK com IPC autorizado e negado, a recusa de leitura, os hashes preservados, os testes Unix de link simbólico e FIFO e a detecção da troca de `|` por `&` nas flags de abertura. O CI usa fixtures sintéticas e exibe os resultados nos logs dos jobs.

### Aceite da importação de perfil e da edição da biblioteca

Registre o SHA e os jobs da matriz Desktop CI. Confira os dez cenários de WebView por plataforma, incluindo importação, edição sob busca e favoritos, reabertura, preservação da origem e recusa real de IPC. Confira também o teste `native_vault_import`. O Windows exercita o Credential Manager do runner. O Ubuntu inicia um Secret Service em uma sessão D-Bus isolada e repete a importação com um endereço de barramento inexistente. O teste usa credenciais fictícias, confere o estado no perfil e, com o cofre disponível, relê e exclui as entradas de teste.

Execute os seletores em uma sessão gráfica descartável de cada plataforma. Inicie o cliente sem argumentos, escolha uma pasta de origem fictícia diferente da localização padrão e cancele o primeiro diálogo. Confirme que a importação continua disponível. Abra o diálogo novamente, escolha a pasta e compare contagens, referências e hashes da origem. Com a busca ou os favoritos ativos, cancele a escolha de um executável inerte, confira que a revisão da biblioteca permaneceu igual e repita escolhendo o arquivo. Verifique a coleção integral depois de limpar o filtro e reabrir o cliente.

Em Linux, repita com o cliente Rust em Flatpak e confira se os caminhos concedidos pelos diálogos permitem a leitura e a reabertura, incluindo acesso ao Secret Service conforme as permissões efetivas. Para a prova de durabilidade, use uma VM descartável com o sistema de arquivos de destino. Interrompa a execução nos pontos de publicação, reinicie e verifique os hashes da origem e o estado publicado conforme o ponto interrompido. Registre o sistema de arquivos, a modalidade de interrupção e o resultado de cada reabertura. [Critérios e checkpoint](PROJECT_STATE.md#entrega-2--importar-o-perfil-e-editar-a-biblioteca)

## Adoção futura

| Ferramenta | Quando adotar |
| --- | --- |
| Criterion | Quando um ponto quente Rust tiver hipótese de desempenho e cenários comparáveis para microbenchmarks. |
| Proptest | Quando invariantes de formatos, estado ou transformações Rust puderem ser expressas sobre um domínio de entradas. |
| Cargo Fuzz | Quando parsers ou decodificadores Rust receberem entradas não confiáveis e houver corpus local e orçamento de execução. |
| Miri | Quando Rust introduzir `unsafe`, FFI isolável ou invariantes de memória que Miri possa exercitar. |
| Vitest | Quando houver lógica React/TypeScript ou componentes com comportamento isolável em testes rápidos. |
| Knip | Quando o frontend tiver pontos de entrada estáveis e uma necessidade de detectar arquivos, exports ou dependências sem uso. |
| Playwright | Quando um fluxo web reproduzível precisar validar navegação, interação ou acessibilidade no navegador. |
| Tauri Driver | Quando contratos dependerem da janela ou do runtime desktop em plataformas compatíveis com o driver. |
| Stryker | Quando fluxos TypeScript críticos tiverem suíte estável e precisarem de avaliação de sensibilidade a mutações. |
| CodeQL | Quando houver linguagens, escopos de análise e licenciamento adequados, com autorização para o modo de execução escolhido. |
| GitHub Actions | Quando os gates locais estiverem reproduzíveis e precisarem rodar em cada contribuição. Amplie o workflow existente com a matriz de plataformas e etapas aplicáveis, mediante autorização. |

## Relatório de qualidade

Registre nível e motivo, ferramentas e comandos, escopo, duração real, resultados (passou, falhou, não aplicável ou não executado), problemas corrigidos, justificativas para verificações dispensadas ou adiadas e pendências que bloqueiem a aprovação. Identifique commit ou diff, plataforma, fixtures e condições de rede, GPU ou outros recursos quando afetarem a evidência.
