# 0007 — Primeira entrega da biblioteca em leitura

**Estado** — Implementado no recorte F01/F08 em 30/11/2026. [Aceitação por plataforma](../PROJECT_STATE.md#entrega-1--biblioteca-em-leitura)

## Contrato

A origem é um argumento nativo com o caminho absoluto de uma cópia `games.json`. A janela chama `get_library` sem argumentos. Rust abre apenas o arquivo indicado, em leitura, verifica se é regular e aplica limites de 16 MiB e 10.000 registros antes da projeção. O leitor aceita o array UTF-8 escrito pela referência, com ou sem BOM. Os registros e ajustes aninhados usam objetos JSON. Arquivo ausente, acesso negado, erro de I/O, JSON inválido, registro incompatível e limite excedido têm códigos distintos. A revisão é o SHA-256 dos bytes lidos, tratado como string opaca na janela.

O DTO desta versão usa `{revision, games, warnings}`. Mantém a ordem do arquivo, IDs históricos, flags, ordens, referências de exibição, preferências FG/qualidade/backend e o indicador histórico de instalação. Converte plataformas numéricas e interpreta `7` junto ao prefixo `Manual_` como Manual. Mantém o número original. Plataformas desconhecidas, IDs ausentes ou em branco e IDs repetidos no mesmo namespace permanecem na coleção com avisos por posição. O leitor exige que o campo de nome seja texto. A leitura de campos alheios à projeção não os divulga por IPC. As referências de mídia e caminhos são informativas. O código da janela renderiza nomes como texto.

A vista normal exclui ocultos e aplica busca por nome sem distinção de caixa. Ordena por `DisplayOrder` e usa a posição no arquivo como desempate. Limpar o filtro restaura essa mesma vista. Os textos da janela usam a preferência de idiomas da WebView entre os 14 idiomas do legado. [Modelo e paridade](0006-data-compatibility.md) · [Referência da busca](../legacy-audit/DESKTOP-DATA.md#superfícies-da-interface)

A lista de comandos é compartilhada pelo gerador do manifesto e pelo registro do handler. A capacidade local concede `allow-get-library` exclusivamente à WebView `main`. A janela restringe navegação à origem da aplicação, bloqueia novas janelas do conteúdo web e roda com CSP local. O modo de teste `webview-smoke` cria uma segunda janela sem grant e usa diretórios WebView descartáveis. [Fronteira desktop](0004-desktop-boundaries.md)

## Dependências fixadas

| Dependências | Função |
| --- | --- |
| `tauri` 2.13.0, `tauri-build` 2.8.0, `@tauri-apps/cli` e `@tauri-apps/api` 2.13.0 | Janela nativa, manifesto, compilação da aplicação e invocação IPC. Versões estáveis da geração 2.13 do Tauri. |
| `serde` 1.0.229 e `serde_json` 1.0.154 | Leitura do formato histórico em Rust e serialização dos DTOs. |
| `sha2` 0.11.2 | Revisão da cópia calculada sobre seus bytes. |
| `libc` 0.2.189, apenas no Unix | Flags nativas de abertura sem seguir o link final e sem bloquear se houver troca para FIFO. Usa `OpenOptionsExt` da biblioteca padrão. |
| `tempfile` 3.27.0, apenas em testes | Diretórios de fixtures isolados com limpeza automática. |
| `react` e `react-dom` 19.3.1 | Renderização e estado da janela Jogos. |
| `typescript` 6.0.3, `@types/react` 19.3.3, `@types/react-dom` 19.3.0, `@types/node` 24.19.4 | Tipos estritos da janela e da configuração Node do Vite. A série TS 6.0 é compatível com o analisador fixado. |
| `vite` 8.4.0 | Empacotamento dos recursos web distribuídos com o binário e servidor local de desenvolvimento. |
| `eslint` 10.16.0 e `typescript-eslint` 8.74.0 | Análise estática do frontend e testes JavaScript. |

As dependências diretas usam versões exatas. `Cargo.lock` e `package-lock.json` registram a resolução transitiva. A aplicação usa o ícone e as cores do legado. O [procedimento de execução](../../desktop/README.md) usa a amostra sintética compartilhada pelos testes Rust, frontend e WebView.
