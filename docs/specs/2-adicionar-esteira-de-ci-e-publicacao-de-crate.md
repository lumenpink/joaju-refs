# Especificação Técnica — Esteira de CI e Publicação de Crate (Ticket #2)

## 1. Contexto e Motivação
Para que o `joaju` e outras ferramentas do ecossistema possam consumir o crate `joaju-refs` de forma desacoplada e versionada pelo Cargo centralizado do ecossistema, o repositório necessita de automação de integração contínua (CI) e publicação de artefatos na forja Gambi (`gambi.2lp.in`).

## 2. Decisões de Arquitetura e Árvore de Escolhas
- **Plataforma de CI:** Forgejo Actions nativa da forja Gambi.
- **Imagem de Execução:** `gambi.2lp.in/lumen/gost-ci-cross:latest`, que possui o toolchain Rust, `cccp` e utilitários de auditoria GOST pré-instalados.
- **Etapas de Verificação:**
  1. `cargo fmt --check` (estilo de código compulsório)
  2. `cargo clippy --all-targets -- -D warnings` (tolerância zero a alertas)
  3. `cargo test` (execução completa dos testes de unidade e especificação)
  4. `cccp check --strict` (auditoria de conformidade GOST 2.0 / Lilya)
- **Etapa de Publicação:**
  - Disparada apenas em commits na branch `main` ou tags de release `v*`.
  - Publica no registry esparso Gambi (`sparse+https://gambi.2lp.in/api/packages/lumen/cargo/`) com autenticação via token.
  - Notifica o Kombinat daemon (`/api/cascade/dispatch`) para propagação automática em cascata.

## 3. Preservação de Manutenibilidade (Para Natasha)
- **Por que Forgejo Actions em vez de scripts manuais?** A esteira garante que nenhuma versão quebrada ou sem conformidade GOST chegue ao registry Gambi, evitando contaminação de dependências no `joaju`.
- **Por que imagem container dedicada?** Isola o ambiente de build evitando divergências locais de versão do compilador Rust.
