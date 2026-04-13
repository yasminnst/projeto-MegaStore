mod produto;
mod busca;

use busca::SistemaBusca;
use produto::Produto;

fn main() {
    let mut sistema = SistemaBusca::novo();

    // Lista de produtos de exemplo
    let produtos = vec![
        Produto {
            id: 1,
            nome: "Notebook Gamer".to_string(),
            categoria: "Eletrônicos".to_string(),
            preco: 4500.0,
        },
        Produto {
            id: 2,
            nome: "Mouse Gamer".to_string(),
            categoria: "Periféricos".to_string(),
            preco: 250.0,
        },
        Produto {
            id: 3,
            nome: "Teclado Mecânico".to_string(),
            categoria: "Periféricos".to_string(),
            preco: 350.0,
        },
        Produto {
            id: 4,
            nome: "Monitor Full HD".to_string(),
            categoria: "Eletrônicos".to_string(),
            preco: 900.0,
        },
    ];

    // Indexação dos produtos
    for produto in produtos {
        sistema.indexar(produto);
    }

    // Busca de exemplo
    let termo = "gamer";
    let resultados = sistema.buscar(termo);

    println!("🔎 Resultados para '{}':", termo);
    for produto in resultados {
        println!(
            "ID: {} | Nome: {} | Categoria: {} | Preço: R${:.2}",
            produto.id, produto.nome, produto.categoria, produto.preco
        );
    }
}