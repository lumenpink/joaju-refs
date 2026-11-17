# Especificação Técnica — Resolução de Referências Bibliográficas a partir de Markdown (Ticket #1)

## 1. Escopo e Propósito

O crate `joaju-refs` é responsável por:
1. Extrair metadados bibliográficos de notas Markdown a partir do YAML frontmatter (padrão Tatupeba/Zotero).
2. Rastrear no texto do documento principal todas as menções bibliográficas:
   - Sintaxe Wikilink: `[[citekey]]`, `[[refs/citekey]]`, `[[citekey|p. 42]]`
   - Sintaxe Pandoc/Typst: `@citekey`, `[@citekey, p. 42]`
3. Configurar estilo de citação através do frontmatter do documento principal:
   - `estilo: autor-data` (padrão ABNT)
   - `estilo: numerico` (Vancouver / IEEE)
4. Substituir as menções no texto por citações in-text formatadas e navegáveis via âncora.
5. Sintetizar a seção final de referências bibliográficas formatadas.

## 2. Modelo de Dados de Referência

Cada nota de literatura contém metadados em YAML:
```yaml
---
title: "Título do Artigo ou Livro"
authors:
  - "[[Silva, João]]"
  - "[[Santos, Maria]]"
year: 2024
citekey: silva2024
doi: "10.1016/j.resp.2024.01.002"
journal: "Revista Brasileira de Medicina"
publisher: "Editora Acadêmica"
tags:
  - referencia_zotero
---
```

## 3. Regras de Formatação

### 3.1 Estilo `autor-data` (Padrão ABNT)
- In-text (1 autor): `(SILVA, 2024)` ou com localizador `(SILVA, 2024, p. 42)`
- In-text (2 autores): `(SILVA; SANTOS, 2024)`
- In-text (3+ autores): `(SILVA et al., 2024)`
- Bibliografia final:
  - Ordenada alfabeticamente por sobrenome do primeiro autor.
  - Sobrenomes em caixa alta.
  - Título em negrito: `SILVA, João; SANTOS, Maria. **Título do Artigo**. 2024. DOI: 10.1016/...`

### 3.2 Estilo `numerico` (Vancouver / IEEE)
- In-text: `[1]` ou com localizador `[1, p. 42]`
- Bibliografia final:
  - Numerada e ordenada pela ordem de primeira citação no documento.
  - Formato: `[1] Silva J, Santos M. Título do Artigo. 2024.`
