# Tutorial: GitHub Actions — Publicando Binários de um Repo Privado para um Repo Público

Este tutorial mostra como configurar um pipeline completo no GitHub Actions onde:

- O **código-fonte** fica em um repo **privado** (`org/meu-projeto-src`)
- O **binário compilado** é publicado automaticamente em um repo **público** (`org/meu-projeto`)
- Um **badge de status** do CI fica visível no README público via Gist

> Os exemplos usam Rust com Cargo, mas a lógica se aplica a qualquer linguagem.

---

## Visão Geral do Fluxo

```text
push/merge em main (repo privado)
        ↓
    ci.yml → roda testes, fmt, clippy
        ↓
    release.yml → build + tag + release no repo privado
        ↓
    publish.yml → release com binário no repo público
        ↓
    update_badge → atualiza badge de CI via Gist
```

---

## Pré-requisitos

- Dois repositórios na mesma organização:
  - `org/meu-projeto-src` — privado (código-fonte)
  - `org/meu-projeto` — público (onde o binário será publicado)
- Seu usuário com permissão **Admin** ou **Write** nos dois repos
- Um Gist público criado no seu perfil pessoal (para o badge)

---

## Parte 1 — Configurar o Gist para o Badge

### 1.1 Criar o Gist

- Acesse [gist.github.com](https://gist.github.com)

- Crie um **Gist público** com um arquivo chamado `meu-projeto-ci.json`

- Conteúdo inicial do arquivo:

```json
{ "schemaVersion": 1, "label": "ci", "message": "passing", "color": "brightgreen" }
```

- Anote o **Gist ID** — é o hash no final da URL:

   ```text
   https://gist.github.com/seu-usuario/7063a5c9dcdef72c95ee28b3b80cb3ef
                                       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
                                       esse é o Gist ID
   ```

---

## Parte 2 — Criar os Personal Access Tokens (PAT)

Você vai precisar de **dois tokens** com escopos diferentes.

### 2.1 Token para o Gist (`GIST_TOKEN`)

`github.com → (seu perfil) → Settings → Developer Settings → Personal Access Tokens → Tokens (classic)`

- Clique em **Generate new token (classic)**
- Marque o escopo: ✅ `gist`
- Copie o token gerado

### 2.2 Token para o repo público (`PUBLIC_REPO_TOKEN`)

Na mesma tela de Tokens (classic):

- Clique em **Generate new token (classic)**
- Marque o escopo: ✅ `repo` (Full control — necessário para criar releases em repos da org)
- Copie o token gerado

> **Importante:** Classic PATs funcionam melhor que Fine-grained tokens para repositórios de organizações.

---

## Parte 3 — Adicionar os Secrets no Repo Privado

Acesse: **github.com/org/meu-projeto-src → Settings → Secrets and variables → Actions**

Crie os seguintes **Repository secrets**:

| Nome | Valor |
| --- | --- |
| `GIST_TOKEN` | Token com escopo `gist` criado no passo 2.1 |
| `PUBLIC_REPO_TOKEN` | Token com escopo `repo` criado no passo 2.2 |

> O `GITHUB_TOKEN` já existe automaticamente — não precisa criar.

---

## Parte 4 — Criar os Workflows

Crie a pasta `.github/workflows/` na raiz do repo **privado** e adicione os três arquivos abaixo.

### 4.1 `ci.yml` — Testes e Orquestração

```yaml
name: CI

on:
  push:
    branches: ["main", "master"]
  pull_request:
    branches: ["main", "master"]

jobs:
  test:
    runs-on: ubuntu-latest

    steps:
      - uses: actions/checkout@v4

      - name: Set up Rust
        uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt, clippy

      - name: Run fmt
        working-directory: ./meu-projeto
        run: cargo fmt --all -- --check

      - name: Run clippy
        working-directory: ./meu-projeto
        run: cargo clippy -- -D warnings

      - name: Run tests
        working-directory: ./meu-projeto
        run: cargo test

  # ----- Atualiza badge no Gist público -----
  update_badge:
    needs: test
    runs-on: ubuntu-latest
    if: always()
    steps:
      - name: Update badge status
        run: |
          STATUS=${{ needs.test.result == 'success' && 'passing' || 'failing' }}
          COLOR=${{ needs.test.result == 'success' && 'brightgreen' || 'red' }}

          curl -s -X PATCH \
            -H "Authorization: token ${{ secrets.GIST_TOKEN }}" \
            -H "Content-Type: application/json" \
            -d "{\"files\":{\"meu-projeto-ci.json\":{\"content\":\"{\\\"schemaVersion\\\":1,\\\"label\\\":\\\"ci\\\",\\\"message\\\":\\\"$STATUS\\\",\\\"color\\\":\\\"$COLOR\\\"}\"}}}" \
            https://api.github.com/gists/SEU_GIST_ID

  # ----- Chama o release apenas em merges na main -----
  release_job:
    needs: test
    if: github.ref == 'refs/heads/main'
    permissions:
      contents: write
    uses: ./.github/workflows/release.yml
    secrets: inherit
```

> Substitua `SEU_GIST_ID` pelo ID copiado no passo 1.1.
> Substitua `meu-projeto-ci.json` pelo nome do arquivo que você criou no Gist.

---

### 4.2 `release.yml` — Build e Release no Repo Privado

```yaml
name: Release

on:
  workflow_call:

permissions:
  contents: write

jobs:
  release:
    runs-on: ubuntu-latest
    outputs:
      version: ${{ steps.version.outputs.version }}

    steps:
      - uses: actions/checkout@v4
        with:
          fetch-depth: 0

      - name: Set up Rust
        uses: dtolnay/rust-toolchain@stable

      # Lê a versão do Cargo.toml
      - name: Get version
        id: version
        run: |
          VERSION=$(cargo metadata --no-deps --format-version=1 | jq -r '.packages[0].version')
          echo "version=$VERSION" >> $GITHUB_OUTPUT

      # Cria a tag git com a versão
      - name: Create git tag
        run: |
          git config user.name "github-actions"
          git config user.email "github-actions@github.com"

          TAG="v${{ steps.version.outputs.version }}"

          if git rev-parse "$TAG" >/dev/null 2>&1; then
            echo "Tag already exists, skipping"
          else
            git tag $TAG
            git push origin $TAG
          fi

      # Instala git-cliff para gerar o changelog
      - name: Install git-cliff
        run: |
          wget https://github.com/orhun/git-cliff/releases/download/v1.3.1/git-cliff-1.3.1-x86_64-unknown-linux-musl.tar.gz
          tar -xzf git-cliff-1.3.1-x86_64-unknown-linux-musl.tar.gz
          sudo mv git-cliff-*/git-cliff /usr/local/bin/

      - name: Generate changelog
        run: git-cliff --config cliff.toml -o CHANGELOG.md

      - name: Load changelog
        run: |
          echo "CHANGELOG<<EOF" >> $GITHUB_ENV
          cat CHANGELOG.md >> $GITHUB_ENV
          echo "EOF" >> $GITHUB_ENV

      # Compila o binário
      - name: Build
        run: |
          mkdir -p dist
          cargo build --release
          cp target/release/meu-projeto dist/meu-projeto-${{ steps.version.outputs.version }}-linux-x86_64

      # Gera checksum
      - name: SHA256
        run: |
          cd dist
          sha256sum meu-projeto* > SHA256SUMS

      # Salva os artefatos para o job de publish
      - name: Upload dist artifact
        uses: actions/upload-artifact@v4
        with:
          name: dist
          path: dist/

      # Cria a release no repo privado
      - name: Create Release (private repo)
        uses: softprops/action-gh-release@v2
        with:
          tag_name: v${{ steps.version.outputs.version }}
          name: Release ${{ steps.version.outputs.version }}
          body: |
            ## Release v${{ steps.version.outputs.version }}

            ${{ env.CHANGELOG }}
          files: dist/*
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}

  # Chama o publish após o release
  publish:
    needs: release
    uses: ./.github/workflows/publish.yml
    with:
      version: ${{ needs.release.outputs.version }}
    secrets: inherit
```

> Substitua `meu-projeto` pelo nome do binário gerado pelo Cargo.

---

### 4.3 `publish.yml` — Publicação no Repo Público

```yaml
name: Publish Binary to Public Repo

on:
  workflow_call:
    inputs:
      version:
        required: true
        type: string

jobs:
  publish:
    runs-on: ubuntu-latest

    steps:
      # Baixa os artefatos gerados no release.yml
      - name: Download dist artifacts
        uses: actions/download-artifact@v4
        with:
          name: dist
          path: dist/

      # Cria a release no repo público com o token pessoal
      - name: Create Release on public repo
        uses: softprops/action-gh-release@v2
        with:
          repository: org/meu-projeto
          tag_name: v${{ inputs.version }}
          name: Release ${{ inputs.version }}
          body: |
            ## meu-projeto v${{ inputs.version }}

            Download the binary for Linux x86_64 below.
          files: dist/*
          token: ${{ secrets.PUBLIC_REPO_TOKEN }}
```

> Substitua `org/meu-projeto` pelo caminho real do seu repo público.
>
> **Atenção:** O token deve ser passado via `token:` dentro do bloco `with:`, **não** como variável de ambiente `GITHUB_TOKEN`. Usar `env: GITHUB_TOKEN` faz o action ignorar seu PAT e usar o token padrão do runner, que não tem acesso ao repo público.

---

## Parte 5 — Badge no README do Repo Público

No `README.md` do repo **público** (`org/meu-projeto`), adicione:

```markdown
![CI](https://img.shields.io/endpoint?url=https://gist.githubusercontent.com/seu-usuario/SEU_GIST_ID/raw/meu-projeto-ci.json)
```

> Substitua `seu-usuario`, `SEU_GIST_ID` e `meu-projeto-ci.json` pelos valores reais.

O badge será atualizado automaticamente a cada push, refletindo o status real do CI do repo privado — sem expor nenhuma informação do código-fonte.

---

## Resumo de Variáveis para Substituir

| Placeholder | O que é |
| --- | --- |
| `org/meu-projeto-src` | Repo privado com o código-fonte |
| `org/meu-projeto` | Repo público onde o binário é publicado |
| `meu-projeto` | Nome do binário gerado pelo Cargo |
| `SEU_GIST_ID` | Hash do Gist (da URL) |
| `meu-projeto-ci.json` | Nome do arquivo criado no Gist |
| `seu-usuario` | Seu usuário GitHub pessoal |

---

## Checklist Final

- [ ] Gist público criado com o arquivo `.json` inicial
- [ ] `GIST_TOKEN` (Classic PAT com escopo `gist`) criado e adicionado como secret no repo privado
- [ ] `PUBLIC_REPO_TOKEN` (Classic PAT com escopo `repo`) criado e adicionado como secret no repo privado
- [ ] `ci.yml` criado em `.github/workflows/` do repo privado
- [ ] `release.yml` criado em `.github/workflows/` do repo privado
- [ ] `publish.yml` criado em `.github/workflows/` do repo privado
- [ ] Badge adicionado no `README.md` do repo público
- [ ] `cliff.toml` presente na raiz do projeto (necessário para o git-cliff gerar o changelog)
