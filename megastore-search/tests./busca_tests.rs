use std::collections::HashMap;

#[derive(Debug, Clone)]
struct Produto {
    id: u32,
    nome: String,
    categoria: String,
    preco: f64,
}

struct SistemaBusca {
    indice: HashMap<String, Vec<Produto>>,
}

impl SistemaBusca {
    fn novo() -> Self {
        Self {
            indice: HashMap::new(),
        }
    }

    fn indexar(&mut self, produto: Produto) {
        for palavra in produto.nome.to_lowercase().split_whitespace() {
            self.indice
                .entry(palavra.to_string())
                .or_insert_with(Vec::new)
                .push(produto.clone());
        }
    }

    fn buscar(&self, termo: &str) -> Vec<Produto> {
        self.indice
            .get(&termo.to_lowercase())
            .cloned()
            .unwrap_or_else(Vec::new)
    }
}

#[test]
fn deve_encontrar_produto_por_nome() {
    let mut sistema = SistemaBusca::novo();

    let produto = Produto {
        id: 1,
        nome: "Notebook Gamer".to_string(),
        categoria: "Eletrônicos".to_string(),
        preco: 4500.0,
    };

    sistema.indexar(produto);
    let resultados = sistema.buscar("notebook");

    assert!(!resultados.is_empty());
}

#[test]
fn deve_retornar_vazio_quando_nao_encontrar() {
    let sistema = SistemaBusca::novo();
    let resultados = sistema.buscar("tablet");

    assert!(resultados.is_empty());
}