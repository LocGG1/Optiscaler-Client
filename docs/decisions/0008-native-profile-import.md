# 0008 — Importação e biblioteca no perfil nativo

Implementado para F01, F05 e F08. O aceite por plataforma consta no [checkpoint da entrega](../PROJECT_STATE.md#entrega-2--importar-o-perfil-e-editar-a-biblioteca).

O perfil nativo usa a raiz de configuração do usuário com o nome `OptiScalerClientRust`. A importação lê o perfil histórico pelo override `OPTISCALER_CLIENT_APPDATA`, pela pasta padrão `OptiscalerClient` ou pela origem selecionada com diálogo nativo. O argumento de linha de comando com uma cópia de `games.json` continua abrindo a visualização em leitura. [Contrato de compatibilidade](0006-data-compatibility.md)

O escritor mantém um lock de arquivo por perfil. Durante a importação, a identidade da tentativa e as referências preparadas para o cofre ficam no diretório irmão `.OptiScalerClientRust.import`. A reexecução reconstrói o subdiretório publicável e reutiliza a identidade quando a origem é a mesma. A troca de origem exige que a ausência de intenção no cofre possa ser verificada. O cliente relê os dados, verifica a origem e publica a árvore em um único movimento no mesmo volume. A biblioteca substitui `library.json` após sincronizar o temporário e usa uma revisão opaca para detectar conflitos. Um erro de durabilidade após mover exige reler o perfil.

Os documentos nativos usam a versão de esquema 1. A biblioteca conserva a coleção integral, os IDs históricos e uma chave opaca própria por registro. A adição manual parte de um executável escolhido pelo usuário e pode derivar o nome desse arquivo. Configuração, perfis, mídia e histórico ficam em documentos próprios. As referências de instalação aguardam reconciliação. O IPC expõe somente os comandos declarados na capacidade da janela principal. O resumo contabiliza objetos importados e pendências. O idioma e a preferência inicial de favoritos vêm das configurações importadas.

O Windows usa Credential Manager e o Linux usa Secret Service síncrono com criptografia pela implementação Rust. As referências são opacas e a releitura do cofre precede a publicação do estado disponível. Sem acesso ao cofre ou com valor divergente, o perfil registra a pendência e mantém a biblioteca utilizável. A intenção acompanha a publicação para permitir reconciliação. O resumo sinaliza credenciais que seguem em claro na origem.

| Dependência direta | Uso nesta entrega |
| --- | --- |
| `tempfile 3.27.0`, `uuid 1.29.3` com `serde` e `v4` | Temporários no mesmo volume, IDs e revisões. |
| `sha2 0.11.3` | Verificação da origem, identificação de objetos e de entradas no cofre. Substituiu a versão retirada 0.11.2 no lockfile. |
| `rfd 0.17.2` com features padrão | Diálogos nativos de seleção da origem e do executável. O Cargo Deny admite ISC apenas para `libloading 0.8.9`, transitiva do backend Wayland. [Licença de libloading](https://docs.rs/crate/libloading/0.8.9/source/LICENSE) |
| `keyring 3.6.3` com `windows-native` ou `sync-secret-service` e `crypto-rust` | Integrações de cofre específicas de cada ambiente, com defaults desativados. |
| `windows-sys 0.61.2` com `Win32_Storage_FileSystem`, `rustix 1.1.6` com `fs` no Linux | Movimento síncrono no Windows e publicação sem substituição no Linux. |

As versões e features constam no [manifesto](../../desktop/src-tauri/Cargo.toml). O [checkpoint](../PROJECT_STATE.md#entrega-2--importar-o-perfil-e-editar-a-biblioteca) registra os cenários executados e as pendências de ambiente.
