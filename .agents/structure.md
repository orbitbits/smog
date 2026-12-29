# Estrutura

```text
smog/src/
  main.rs         fluxo principal e códigos de saída
  cli.rs          opções da linha de comando
  config.rs       nome, versão, licença e créditos
  targets.rs      transforma os argumentos em arquivos, links, pastas e dispositivos
  mounts.rs       tabela de montagens
  clean.rs        coordena a destruição de arquivos, lixeira e dispositivos
  shred/          um arquivo: passadas, verificação, renomeação e progresso
  file_utils.rs   pastas, depois que os arquivos foram destruídos
  trash_utils.rs  onde ficam as lixeiras
  free_space.rs   espaço livre
  disk.rs         dispositivos de bloco (ioctl)
  sysfs.rs        discos, partições e quem os usa
  sys_checks.rs   usuário e diretórios HOME
  report.rs       resultado da operação e JSON
  output.rs       escrita no terminal que nunca interrompe uma operação
  icons.rs        símbolos do terminal
  macros.rs       macros de saída
  gui/            janela
smog/tests/       testes do binário
docs/site/        documentação por versão, publicada no site
docs/man/         man page (fonte em Markdown)
packaging/        pacotes deb, rpm e do Arch
tools/linux.sh    instalador
tools/scripts/    scripts usados pelo Makefile e pelo CI
```

Caminho de um pedido: `cli` → `targets` (resolve e recusa) → `clean` (confirma e
coordena) → `shred` ou `disk` (destrói) → `report` (resultado) → `main` (código de
saída).
