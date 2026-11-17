use joaju_refs::{parse_reference_note, process_references, ReferenceNote};
use std::collections::HashMap;

#[test]
fn test_parse_reference_note_from_yaml_frontmatter() {
    let md = r#"---
title: "Fisiologia Respiratória e Ventilação Mecânica"
authors:
  - "[[Silva, João]]"
  - "[[Santos, Maria]]"
year: 2024
citekey: silva2024
doi: "10.1016/j.resp.2024.01.002"
tags:
  - referencia_zotero
---

# Conteúdo anotado
"#;

    let parsed = parse_reference_note(md).expect("Deve extrair nota de referência");
    assert_eq!(parsed.citekey, "silva2024");
    assert_eq!(
        parsed.title,
        "Fisiologia Respiratória e Ventilação Mecânica"
    );
    assert_eq!(parsed.year, Some(2024));
    assert_eq!(parsed.authors.len(), 2);
    assert_eq!(parsed.authors[0], "Silva, João");
    assert_eq!(parsed.authors[1], "Santos, Maria");
    assert_eq!(parsed.doi.as_deref(), Some("10.1016/j.resp.2024.01.002"));
}

#[test]
fn test_process_references_author_date_abnt() {
    let doc = r#"---
title: Meu Artigo Científico
referencias:
  estilo: autor-data
---

Segundo [[silva2024]], os parâmetros estão corretos.
Como detalhado em [[silva2024|p. 42]], a complacência foi medida.
Veja também a nota comum [[Minha Nota Pessoal]] que não é referência.
"#;

    let mut refs = HashMap::new();
    refs.insert(
        "silva2024".to_string(),
        ReferenceNote {
            citekey: "silva2024".to_string(),
            title: "Fisiologia Respiratória e Ventilação Mecânica".to_string(),
            authors: vec!["Silva, João".to_string(), "Santos, Maria".to_string()],
            year: Some(2024),
            doi: Some("10.1016/j.resp.2024.01.002".to_string()),
            publisher: None,
            journal: None,
        },
    );

    let output = process_references(doc, &refs);

    // No texto: autor-data da ABNT
    assert!(
        output.contains(r##"<a class="citation" href="#ref-silva2024">(SILVA; SANTOS, 2024)</a>"##)
    );
    assert!(output.contains(
        r##"<a class="citation" href="#ref-silva2024">(SILVA; SANTOS, 2024, p. 42)</a>"##
    ));

    // Nota comum não deve ser alterada
    assert!(output.contains("[[Minha Nota Pessoal]]"));

    // Bibliografia gerada no final
    assert!(output.contains("## Referências"));
    assert!(output.contains(r##"id="ref-silva2024""##));
    assert!(output.contains("SILVA, João; SANTOS, Maria"));
    assert!(output.contains("Fisiologia Respiratória e Ventilação Mecânica"));
    assert!(output.contains("https://doi.org/10.1016/j.resp.2024.01.002"));
}

#[test]
fn test_process_references_numeric_style() {
    let doc = r#"---
title: Artigo Estilo Vancouver
referencias:
  estilo: numerico
---

Conforme observado em [[alfa2021]] e confirmado por [[beta2023|p. 10]].
"#;

    let mut refs = HashMap::new();
    refs.insert(
        "alfa2021".to_string(),
        ReferenceNote {
            citekey: "alfa2021".to_string(),
            title: "Primeiro Estudo Clínico".to_string(),
            authors: vec!["Alfa, Carlos".to_string()],
            year: Some(2021),
            doi: None,
            publisher: None,
            journal: None,
        },
    );
    refs.insert(
        "beta2023".to_string(),
        ReferenceNote {
            citekey: "beta2023".to_string(),
            title: "Segundo Estudo Experimental".to_string(),
            authors: vec!["Beta, Beatriz".to_string()],
            year: Some(2023),
            doi: None,
            publisher: None,
            journal: None,
        },
    );

    let output = process_references(doc, &refs);

    // Estilo numérico: [1] e [2, p. 10]
    assert!(output.contains(r##"<a class="citation" href="#ref-alfa2021">[1]</a>"##));
    assert!(output.contains(r##"<a class="citation" href="#ref-beta2023">[2, p. 10]</a>"##));

    // Seção de referências numerada na ordem
    assert!(output.contains("[1] ALFA, Carlos."));
    assert!(output.contains("[2] BETA, Beatriz."));
}

#[test]
fn test_process_references_pandoc_at_syntax() {
    let doc = r#"Citação direta @silva2024 e citação composta [@silva2024, p. 15]."#;

    let mut refs = HashMap::new();
    refs.insert(
        "silva2024".to_string(),
        ReferenceNote {
            citekey: "silva2024".to_string(),
            title: "Fisiologia Respiratória".to_string(),
            authors: vec!["Silva, João".to_string()],
            year: Some(2024),
            doi: None,
            publisher: None,
            journal: None,
        },
    );

    let output = process_references(doc, &refs);
    assert!(output.contains(r##"<a class="citation" href="#ref-silva2024">(SILVA, 2024)</a>"##));
    assert!(
        output.contains(r##"<a class="citation" href="#ref-silva2024">(SILVA, 2024, p. 15)</a>"##)
    );
}
