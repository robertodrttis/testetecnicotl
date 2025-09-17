use serde::{Deserialize, Serialize};

/// Representa um empreendimento imobiliário
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Empreendimento {
    pub construtora: String,
    pub cidade: String,
    #[serde(rename = "area-do-terreno")]
    pub area_do_terreno: f64,
    #[serde(rename = "numero-de-torres")]
    pub numero_de_torres: u32,
    #[serde(rename = "altura-da-torre")]
    pub altura_da_torre: f64,
    #[serde(rename = "area-da-torre")]
    pub area_da_torre: f64,
    #[serde(rename = "area-de-lazer", skip_serializing_if = "Option::is_none")]
    pub area_de_lazer: Option<f64>,
}

impl Empreendimento {
    /// Calcula a área total das torres
    pub fn area_total_torres(&self) -> f64 {
        self.numero_de_torres as f64 * self.area_da_torre
    }

    /// Calcula o percentual da área das torres em relação ao terreno
    pub fn percentual_area_torres(&self) -> f64 {
        (self.area_total_torres() / self.area_do_terreno) * 100.0
    }

    /// Calcula o percentual da área de lazer em relação ao terreno
    pub fn percentual_area_lazer(&self) -> Option<f64> {
        self.area_de_lazer.map(|area| (area / self.area_do_terreno) * 100.0)
    }
}

/// Resultado da validação de um empreendimento
#[derive(Debug, Clone, PartialEq)]
pub struct ResultadoValidacao {
    pub empreendimento: Empreendimento,
    pub valido: bool,
    pub erros: Vec<String>,
}

impl ResultadoValidacao {
    pub fn novo(empreendimento: Empreendimento) -> Self {
        Self {
            empreendimento,
            valido: true,
            erros: Vec::new(),
        }
    }

    pub fn adicionar_erro(&mut self, erro: String) {
        self.erros.push(erro);
        self.valido = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_area_total_torres() {
        let empreendimento = Empreendimento {
            construtora: "Teste".to_string(),
            cidade: "São Paulo".to_string(),
            area_do_terreno: 1000.0,
            numero_de_torres: 2,
            altura_da_torre: 25.0,
            area_da_torre: 300.0,
            area_de_lazer: Some(150.0),
        };

        assert_eq!(empreendimento.area_total_torres(), 600.0);
    }

    #[test]
    fn test_percentual_area_torres() {
        let empreendimento = Empreendimento {
            construtora: "Teste".to_string(),
            cidade: "São Paulo".to_string(),
            area_do_terreno: 1000.0,
            numero_de_torres: 2,
            altura_da_torre: 25.0,
            area_da_torre: 300.0,
            area_de_lazer: Some(150.0),
        };

        assert_eq!(empreendimento.percentual_area_torres(), 60.0);
    }

    #[test]
    fn test_percentual_area_lazer() {
        let empreendimento = Empreendimento {
            construtora: "Teste".to_string(),
            cidade: "São Paulo".to_string(),
            area_do_terreno: 1000.0,
            numero_de_torres: 2,
            altura_da_torre: 25.0,
            area_da_torre: 300.0,
            area_de_lazer: Some(150.0),
        };

        assert_eq!(empreendimento.percentual_area_lazer(), Some(15.0));
    }
}
