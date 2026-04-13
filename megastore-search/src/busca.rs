use std::collections::HashMap;
use crate::produto::Produto;

pub struct SistemaBusca {
    indice: HashMap<String, Vec<Produto>>,
}

impl SistemaBusca {
    pub fn novo() -> Self {
        Self {
            indice: HashMap::new(),
        }
    }

    // Indexa os produtos com base nas palavras do nome
    pub fn indexar(&mut self, produto: Produto) {
        for palavra in produto.nome.to_lowercase().split_whitespace() {
            self.indice
                .entry(palavra.to_string())
                .or_insert_with(Vec::new)
                .push(produto.clone());
        }
    }

    // Realiza a busca por palavra-chave
    pub fn buscar(&self, termo: &str) -> Vec<Produto> {
        self.indice
            .get(&termo.to_lowercase())
            .cloned()
            .unwrap_or_else(Vec::new)
    }
}