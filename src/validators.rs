use std::collections::HashMap;
use crate::{Empreendimento, ResultadoValidacao, Regra};

/// Validador principal que aplica regras baseadas em cidade e construtora
#[derive(Debug)]
pub struct ValidadorEmpreendimentos {
    regras_padrao: Vec<Box<dyn Regra>>,
    regras_por_cidade: HashMap<String, Vec<Box<dyn Regra>>>,
    regras_por_construtora: HashMap<String, Vec<Box<dyn Regra>>>,
}

impl ValidadorEmpreendimentos {
    pub fn novo() -> Self {
        Self {
            regras_padrao: Vec::new(),
            regras_por_cidade: HashMap::new(),
            regras_por_construtora: HashMap::new(),
        }
    }

    /// Adiciona uma regra padrão que se aplica a todos os empreendimentos
    pub fn adicionar_regra_padrao(&mut self, regra: Box<dyn Regra>) {
        self.regras_padrao.push(regra);
    }

    /// Adiciona uma regra específica para uma cidade
    pub fn adicionar_regra_cidade(&mut self, cidade: String, regra: Box<dyn Regra>) {
        self.regras_por_cidade
            .entry(cidade)
            .or_insert_with(Vec::new)
            .push(regra);
    }

    /// Adiciona uma regra específica para uma construtora
    pub fn adicionar_regra_construtora(&mut self, construtora: String, regra: Box<dyn Regra>) {
        self.regras_por_construtora
            .entry(construtora)
            .or_insert_with(Vec::new)
            .push(regra);
    }

    /// Valida um empreendimento aplicando todas as regras relevantes
    pub fn validar(&self, empreendimento: &Empreendimento) -> ResultadoValidacao {
        let mut resultado = ResultadoValidacao::novo(empreendimento.clone());

        // Aplicar regras padrão
        for regra in &self.regras_padrao {
            let erros = regra.validar(empreendimento);
            for erro in erros {
                resultado.adicionar_erro(erro);
            }
        }

        // Aplicar regras específicas da cidade
        if let Some(regras_cidade) = self.regras_por_cidade.get(&empreendimento.cidade) {
            for regra in regras_cidade {
                let erros = regra.validar(empreendimento);
                for erro in erros {
                    resultado.adicionar_erro(erro);
                }
            }
        }

        // Aplicar regras específicas da construtora
        if let Some(regras_construtora) = self.regras_por_construtora.get(&empreendimento.construtora) {
            for regra in regras_construtora {
                let erros = regra.validar(empreendimento);
                for erro in erros {
                    resultado.adicionar_erro(erro);
                }
            }
        }

        resultado
    }

    /// Valida uma lista de empreendimentos
    pub fn validar_lista(&self, empreendimentos: &[Empreendimento]) -> Vec<ResultadoValidacao> {
        empreendimentos
            .iter()
            .map(|emp| self.validar(emp))
            .collect()
    }
}

/// Builder para facilitar a criação de validadores com configurações específicas
pub struct ValidadorBuilder {
    validador: ValidadorEmpreendimentos,
}

impl ValidadorBuilder {
    pub fn novo() -> Self {
        Self {
            validador: ValidadorEmpreendimentos::novo(),
        }
    }

    pub fn com_regras_padrao(mut self) -> Self {
        use crate::rules::{RegraAlturaTorre, RegraAreaTorres, RegraAreaLazer};
        
        self.validador.adicionar_regra_padrao(Box::new(RegraAlturaTorre::default()));
        self.validador.adicionar_regra_padrao(Box::new(RegraAreaTorres::default()));
        self.validador.adicionar_regra_padrao(Box::new(RegraAreaLazer::default()));
        
        self
    }

    pub fn com_regras_rio_de_janeiro(mut self) -> Self {
        use crate::rules::{RegraAlturaTorre, RegraAreaTorres};
        
        // Rio de Janeiro: apenas regras 1 e 2
        self.validador.adicionar_regra_cidade(
            "Rio de Janeiro".to_string(),
            Box::new(RegraAlturaTorre::default())
        );
        self.validador.adicionar_regra_cidade(
            "Rio de Janeiro".to_string(),
            Box::new(RegraAreaTorres::default())
        );
        
        self
    }

    pub fn com_regras_sao_paulo(mut self) -> Self {
        use crate::rules::{RegraAreaTorres, RegraAreaLazer};
        
        // São Paulo: regras 2 e 3
        self.validador.adicionar_regra_cidade(
            "São Paulo".to_string(),
            Box::new(RegraAreaTorres::default())
        );
        self.validador.adicionar_regra_cidade(
            "São Paulo".to_string(),
            Box::new(RegraAreaLazer::default())
        );
        
        self
    }

    pub fn com_regras_boituva(mut self) -> Self {
        use crate::rules::RegraNumeroMaximoTorres;
        
        // Boituva: máximo 5 torres
        self.validador.adicionar_regra_cidade(
            "Boituva".to_string(),
            Box::new(RegraNumeroMaximoTorres { numero_maximo: 5 })
        );
        
        self
    }

    pub fn com_regras_guaratingueta(mut self) -> Self {
        use crate::rules::RegraAlturaLimitadaPorTorres;
        
        // Guaratinguetá: altura limitada por número de torres
        let limites = vec![
            (2, 25.0),  // 1-2 torres: 25m
            (3, 20.0),  // 3 torres: 20m
            (u32::MAX, 15.0), // 4+ torres: 15m
        ];
        
        self.validador.adicionar_regra_cidade(
            "Guaratinguetá".to_string(),
            Box::new(RegraAlturaLimitadaPorTorres { limites })
        );
        
        self
    }

    pub fn com_regras_construtora_alpha(mut self) -> Self {
        use crate::rules::RegraAreaLazerObrigatoria;
        
        // Construtora Alpha: área de lazer obrigatória (10% mínimo)
        self.validador.adicionar_regra_construtora(
            "Alpha".to_string(),
            Box::new(RegraAreaLazerObrigatoria { percentual_minimo: 10.0 })
        );
        
        self
    }

    pub fn build(self) -> ValidadorEmpreendimentos {
        self.validador
    }
}

/// Função utilitária para criar um validador com todas as regras configuradas
pub fn criar_validador_completo() -> ValidadorEmpreendimentos {
    ValidadorBuilder::novo()
        .com_regras_rio_de_janeiro()
        .com_regras_sao_paulo()
        .com_regras_boituva()
        .com_regras_guaratingueta()
        .com_regras_construtora_alpha()
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::{RegraAlturaTorre, RegraAreaTorres};

    fn criar_empreendimento_teste() -> Empreendimento {
        Empreendimento {
            construtora: "Teste".to_string(),
            cidade: "São Paulo".to_string(),
            area_do_terreno: 1000.0,
            numero_de_torres: 2,
            altura_da_torre: 25.0,
            area_da_torre: 300.0,
            area_de_lazer: Some(150.0),
        }
    }

    #[test]
    fn test_validador_sem_regras() {
        let validador = ValidadorEmpreendimentos::novo();
        let empreendimento = criar_empreendimento_teste();
        let resultado = validador.validar(&empreendimento);
        
        assert!(resultado.valido);
        assert!(resultado.erros.is_empty());
    }

    #[test]
    fn test_validador_com_regra_padrao() {
        let mut validador = ValidadorEmpreendimentos::novo();
        validador.adicionar_regra_padrao(Box::new(RegraAlturaTorre::default()));
        
        let empreendimento = criar_empreendimento_teste();
        let resultado = validador.validar(&empreendimento);
        
        assert!(resultado.valido);
    }

    #[test]
    fn test_validador_com_regra_cidade() {
        let mut validador = ValidadorEmpreendimentos::novo();
        validador.adicionar_regra_cidade(
            "São Paulo".to_string(),
            Box::new(RegraAreaTorres::default())
        );
        
        let empreendimento = criar_empreendimento_teste();
        let resultado = validador.validar(&empreendimento);
        
        assert!(resultado.valido);
    }

    #[test]
    fn test_builder_com_regras_padrao() {
        let validador = ValidadorBuilder::novo()
            .com_regras_padrao()
            .build();
        
        let empreendimento = criar_empreendimento_teste();
        let resultado = validador.validar(&empreendimento);
        
        assert!(resultado.valido);
    }

    #[test]
    fn test_validador_lista() {
        let validador = ValidadorBuilder::novo()
            .com_regras_padrao()
            .build();
        
        let empreendimentos = vec![
            criar_empreendimento_teste(),
            criar_empreendimento_teste(),
        ];
        
        let resultados = validador.validar_lista(&empreendimentos);
        assert_eq!(resultados.len(), 2);
        assert!(resultados.iter().all(|r| r.valido));
    }
}
