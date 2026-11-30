# 0003 — Contratos de paridade para recuperação e biblioteca

Aceito como referência de testes em 30/11/2026.

## Contexto

A auditoria estática identificou risco de perda de originais do jogo e de registros da biblioteca. Os experimentos Windows x64 na versão 1.0.8 de `f24058f` reproduziram os defeitos e também verificaram controles de sucesso, rollback e recuperação em disco. [Instalação e recuperação](../legacy-audit/EXPERIMENTS.md) · [Biblioteca](../legacy-audit/EXPERIMENTS-LIBRARY.md)

## Decisão

- Preservar a restauração por conteúdo dos originais entre versões, o rollback após erro de cópia e a recuperação repetível de backup local antigo. Reconhecer instalações confirmadas com marcadores válidos. Verificar com I01, I02, I04 e I05.
- Tornar recuperáveis os estados incompletos após interrupção ou falha parcial. Manter os originais e seus registros até verificar a restauração. Sinalizar pendências e permitir retomar após liberar o destino. Restringir a remoção a arquivos e diretórios comprovadamente próprios. Verificar com I03 e I06–I10.
- Usar a biblioteca integral para mutação e persistência. Aplicar busca e filtros à vista. Preservar entradas manuais, nome, capas, ícones, favoritos, ocultação, ordem e preferências ao mesclar o resultado do scan por identidade. Verificar as mudanças por jogo e pela releitura da coleção persistida em LIB-01–LIB-06.

## Consequências

Os casos futuros em Rust devem ter asserções pelos resultados esperados nos relatórios. Para disco, compare nomes e hashes após falha, reinício, correção e nova tentativa. Para biblioteca, confira a vista filtrada, o conteúdo persistido e a biblioteca carregada novamente. Os cenários pendentes por plataforma continuam parte dos critérios de saída da referência funcional. [Mapa de migração](../MIGRATION_MAP.md) · [Roteiro](../ROADMAP.md)
