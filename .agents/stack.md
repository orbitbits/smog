# Stack

| Item | Uso |
|---|---|
| Rust 1.94.1, edição 2024 | `rust-toolchain.toml`; indentação de 2 espaços (`rustfmt.toml`) |
| `clap`, `clap_complete` | Linha de comando e completions |
| `rayon` | Arquivos processados em paralelo |
| `rand`, `getrandom` | Dados aleatórios das passadas |
| `nix`, `libc` | Usuário, sinais, renomeação segura, flags de abertura e ioctl |
| `walkdir`, `glob` | Percorrer pastas e padrões |
| `indicatif`, `owo-colors` | Progresso e cores no terminal |
| `iced` | Janela opcional (`SMOG_USE_GUI=1`) |
| `serde`, `serde_json` | Relatório `--json` |
| `tempfile` | Só nos testes |

Ferramentas: `make`, `git-cliff` (changelog), `pandoc` (man page), `cargo-deny`,
`cargo-audit`, `shellcheck`, `actionlint`, Docker ou Podman (testes dos pacotes).

Dependência nova precisa de motivo e de licença aceita em `deny.toml`. Depois de mudar
dependências: `make deny` e `make third-party`.
