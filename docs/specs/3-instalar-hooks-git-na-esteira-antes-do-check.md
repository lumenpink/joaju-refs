# Especificação Técnica — Instalação de Git Hooks no Ambiente de CI (Ticket #3)

## 1. Contexto e Motivação
Na esteira de CI do Forgejo, o clone do repositório (`actions/checkout@v4`) cria uma working tree sem a pasta `.git/hooks/`.
Como consequência, a auditoria estrita do GOST (`cccp check --strict`) falha na diretiva `KOLLONTAI-018` por ausência do hook `commit-msg`.

## 2. Solução Técnica
Adicionar o comando `cccp hook -i` imediatamente antes de `cccp check --strict` no job `check-and-test` em `.forgejo/workflows/ci.yml`.

## 3. Preservação de Manutenibilidade (Para Natasha)
- **Por que `cccp hook -i` no job de CI?** A conformidade com o perfil Lilya/GOST 2.0 exige a presença de hooks válidos no repositório. O comando restaura os hooks no container de CI sem exigir commits manuais de scripts de hook no histórico do Git.
