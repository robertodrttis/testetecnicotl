pub mod models;
pub mod readers;
pub mod validators;
pub mod rules;
pub mod errors;

pub use models::*;
pub use readers::*;
pub use validators::*;
pub use rules::*;
pub use errors::*;

#[cfg(test)]
mod integration_tests {
    use super::*;
    use tempfile::NamedTempFile;
    use std::io::Write;

    #[test]
    fn test_sistema_completo_json() -> Result<()> {
        // Criar arquivo JSON temporário
        let json_content = r#"[
            {
                "construtora": "Teste SA",
                "cidade": "São Paulo",
                "area-do-terreno": 1000.0,
                "numero-de-torres": 2,
                "altura-da-torre": 25.0,
                "area-da-torre": 300.0,
                "area-de-lazer": 150.0
            }
        ]"#;

        let mut temp_file = NamedTempFile::with_suffix(".json")?;
        temp_file.write_all(json_content.as_bytes())?;

        // Testar leitura
        let empreendimentos = ler_empreendimentos(temp_file.path())?;
        assert_eq!(empreendimentos.len(), 1);

        // Testar validação
        let validador = criar_validador_completo();
        let resultados = validador.validar_lista(&empreendimentos);
        
        assert_eq!(resultados.len(), 1);
        // São Paulo usa regras 2 e 3, este empreendimento deve passar
        assert!(resultados[0].valido);

        Ok(())
    }

    #[test]
    fn test_regras_especificas_rio_de_janeiro() -> Result<()> {
        let empreendimento = Empreendimento {
            construtora: "Construtora RJ".to_string(),
            cidade: "Rio de Janeiro".to_string(),
            area_do_terreno: 1000.0,
            numero_de_torres: 3, // Múltiplas torres
            altura_da_torre: 25.0,
            area_da_torre: 300.0,
            area_de_lazer: None, // Sem área de lazer
        };

        let validador = criar_validador_completo();
        let resultado = validador.validar(&empreendimento);

        // Rio de Janeiro só aplica regras 1 e 2, não precisa de área de lazer
        assert!(resultado.valido);

        Ok(())
    }

    #[test]
    fn test_regras_especificas_sao_paulo() -> Result<()> {
        let empreendimento = Empreendimento {
            construtora: "Construtora SP".to_string(),
            cidade: "São Paulo".to_string(),
            area_do_terreno: 1000.0,
            numero_de_torres: 3, // Múltiplas torres
            altura_da_torre: 25.0,
            area_da_torre: 300.0,
            area_de_lazer: None, // Sem área de lazer
        };

        let validador = criar_validador_completo();
        let resultado = validador.validar(&empreendimento);

        // São Paulo aplica regras 2 e 3, precisa de área de lazer para múltiplas torres
        assert!(!resultado.valido);
        assert!(resultado.erros.iter().any(|e| e.contains("área de lazer")));

        Ok(())
    }

    #[test]
    fn test_regras_boituva() -> Result<()> {
        let empreendimento = Empreendimento {
            construtora: "Construtora Boituva".to_string(),
            cidade: "Boituva".to_string(),
            area_do_terreno: 2000.0,
            numero_de_torres: 6, // Mais de 5 torres
            altura_da_torre: 20.0,
            area_da_torre: 200.0,
            area_de_lazer: Some(300.0),
        };

        let validador = criar_validador_completo();
        let resultado = validador.validar(&empreendimento);

        // Boituva permite máximo 5 torres
        assert!(!resultado.valido);
        assert!(resultado.erros.iter().any(|e| e.contains("5")));

        Ok(())
    }

    #[test]
    fn test_regras_guaratingueta() -> Result<()> {
        let empreendimento = Empreendimento {
            construtora: "Construtora Guará".to_string(),
            cidade: "Guaratinguetá".to_string(),
            area_do_terreno: 1500.0,
            numero_de_torres: 4, // 4 torres = máximo 15m
            altura_da_torre: 18.0, // Acima do limite
            area_da_torre: 200.0,
            area_de_lazer: Some(200.0),
        };

        let validador = criar_validador_completo();
        let resultado = validador.validar(&empreendimento);

        // Guaratinguetá: 4 torres permite máximo 15m
        assert!(!resultado.valido);
        assert!(resultado.erros.iter().any(|e| e.contains("15.0m")));

        Ok(())
    }

    #[test]
    fn test_construtora_alpha() -> Result<()> {
        let empreendimento = Empreendimento {
            construtora: "Alpha".to_string(),
            cidade: "Qualquer Cidade".to_string(),
            area_do_terreno: 1000.0,
            numero_de_torres: 1, // Uma torre apenas
            altura_da_torre: 20.0,
            area_da_torre: 300.0,
            area_de_lazer: None, // Alpha sempre precisa de área de lazer
        };

        let validador = criar_validador_completo();
        let resultado = validador.validar(&empreendimento);

        // Alpha sempre precisa de área de lazer
        assert!(!resultado.valido);
        assert!(resultado.erros.iter().any(|e| e.contains("obrigatória")));

        Ok(())
    }

    #[test]
    fn test_multiplas_violacoes() -> Result<()> {
        let empreendimento = Empreendimento {
            construtora: "Construtora Problema".to_string(),
            cidade: "São Paulo".to_string(),
            area_do_terreno: 1000.0,
            numero_de_torres: 2,
            altura_da_torre: 35.0, // Muito alta (se aplicasse regra 1)
            area_da_torre: 500.0, // 100% da área do terreno
            area_de_lazer: Some(50.0), // Apenas 5% (precisa de 10%)
        };

        let validador = ValidadorBuilder::novo()
            .com_regras_padrao() // Aplicar todas as 3 regras
            .build();
            
        let resultado = validador.validar(&empreendimento);

        // Deve ter múltiplas violações
        assert!(!resultado.valido);
        assert!(resultado.erros.len() >= 2); // Pelo menos altura e área de lazer

        Ok(())
    }
}