use sistema_empreendimentos::{
    ler_empreendimentos, criar_validador_completo, ValidadorBuilder
};

fn main() -> anyhow::Result<()> {
    println!("=== Sistema de Validação de Empreendimentos ===\n");

    // Exemplo 1: Validação com regras padrão
    println!("1. Testando com regras padrão (todas as 3 regras):");
    let empreendimentos = ler_empreendimentos("exemplos/empreendimentos.json")?;
    
    let validador_padrao = ValidadorBuilder::novo()
        .com_regras_padrao()
        .build();

    for resultado in validador_padrao.validar_lista(&empreendimentos) {
        println!("  Empreendimento: {} - {} ({})", 
            resultado.empreendimento.construtora,
            resultado.empreendimento.cidade,
            if resultado.valido { "✅ VÁLIDO" } else { "❌ INVÁLIDO" }
        );
        
        for erro in &resultado.erros {
            println!("    - {}", erro);
        }
    }

    println!("\n" + &"=".repeat(60) + "\n");

    // Exemplo 2: Validação com regras específicas por cidade
    println!("2. Testando com regras específicas por cidade:");
    let validador_completo = criar_validador_completo();

    for resultado in validador_completo.validar_lista(&empreendimentos) {
        println!("  Empreendimento: {} - {} ({})", 
            resultado.empreendimento.construtora,
            resultado.empreendimento.cidade,
            if resultado.valido { "✅ VÁLIDO" } else { "❌ INVÁLIDO" }
        );
        
        for erro in &resultado.erros {
            println!("    - {}", erro);
        }
    }

    println!("\n" + &"=".repeat(60) + "\n");

    // Exemplo 3: Testando diferentes formatos de arquivo
    println!("3. Testando leitura de diferentes formatos:");
    
    let formatos = vec![
        ("JSON", "exemplos/empreendimentos.json"),
        ("CSV", "exemplos/empreendimentos.csv"),
    ];

    for (formato, arquivo) in formatos {
        match ler_empreendimentos(arquivo) {
            Ok(emps) => println!("  ✅ {} - {} empreendimentos lidos", formato, emps.len()),
            Err(e) => println!("  ❌ {} - Erro: {}", formato, e),
        }
    }

    Ok(())
}
