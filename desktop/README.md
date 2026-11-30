# OptiScaler Client em Rust

O novo cliente importa por cópia para um perfil Rust separado. Na primeira abertura sem argumentos, escolha a origem no diálogo ou use a localização padrão. A janela Jogos permite favoritar, ocultar, renomear, reordenar, adicionar pelo executável e remover registros. Abra novamente para conferir as edições no perfil nativo. Para visualizar uma cópia de `games.json` em modo de leitura, passe seu caminho absoluto ao executável. [Perfil e dependências](../docs/decisions/0008-native-profile-import.md) · [Roteiro](../docs/ROADMAP.md)

## Executar no Windows

Use Rust MSVC 1.92 ou superior, [Microsoft C++ Build Tools e WebView2](https://v2.tauri.app/start/prerequisites/#windows) e uma versão Node compatível com `package.json`. Na raiz do repositório, compile a aplicação, copie a amostra fictícia e abra a janela.

```powershell
Set-Location desktop
npm.cmd ci
npm.cmd run tauri -- build --no-bundle -- --locked
$sample = New-Item -ItemType Directory -Path (Join-Path ([IO.Path]::GetTempPath()) ("optiscaler-" + [guid]::NewGuid()))
$copy = Join-Path $sample.FullName 'games.json'
Copy-Item -LiteralPath 'src-tauri/tests/fixtures/games.json' -Destination $copy
& '.\src-tauri\target\release\optiscaler-desktop.exe' $copy
```

Busque `ÓRBITA` para ver apenas **Órbita Lunar**. Use o botão de limpeza ou Esc no campo para restaurar a lista. O jogo oculto fica na coleção lida e o DTO conserva os dois registros com o ID duplicado da amostra.

## Testes

Execute em `desktop`. O teste abre a janela principal e uma segunda WebView sem permissões. Usa cópias, perfis nativos, perfis WebView e ACLs descartáveis. A suíte confere a importação, a edição sob filtro, a reabertura e os hashes. Use uma sessão gráfica e um usuário comum para o teste de acesso negado.

```powershell
npm.cmd run lint
npm.cmd test
npm.cmd run build
cargo nextest run --locked --manifest-path src-tauri/Cargo.toml --features webview-smoke
cargo build --locked --manifest-path src-tauri/Cargo.toml --features webview-smoke
npm.cmd run test:webview
```

Para Linux, instale os headers de desenvolvimento do D-Bus e os pré-requisitos Tauri da distribuição. Execute os mesmos testes com `npm` em uma sessão gráfica WebKitGTK. Em um runner sem sessão gráfica, use `dbus-run-session -- xvfb-run --auto-servernum npm run test:webview` após o build com `webview-smoke`. Após `npm run tauri -- build --no-bundle -- --locked`, o binário é `src-tauri/target/release/optiscaler-desktop`. Passe o caminho absoluto de uma cópia descartável de `games.json`. [Pré-requisitos Tauri](https://v2.tauri.app/start/prerequisites/#linux) · [CI desktop](../docs/TESTING.md#ci-desktop) · [Evidências e pendências](../docs/PROJECT_STATE.md#entrega-2--importar-o-perfil-e-editar-a-biblioteca)
