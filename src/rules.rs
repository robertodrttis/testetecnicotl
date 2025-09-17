use crate::{Empreendimento, ResultadoValidacao};

/// Trait para regras de validação
pub trait Regra {
    fn validar(&self, empreendimento: &Empreendimento) -> Vec<String>;
    fn nome(&self) -> &str;
}

/// Regra 1: Torres devem ter menos de 30m de altura
#[derive(Debug, Clone)]
pub struct RegraAlturaTorre {
    pub altura_maxima: f64,
}

impl Default for RegraAlturaTorre {
    fn default() -> Self {
        Self {
            altura_maxima: 30.0,
        }
    }
}

impl Regra for RegraAlturaTorre {
    fn validar(&self, empreendimento: &Empreendimento) -> Vec<String> {
        let mut erros = Vec::new();
        
        if empreendimento.altura_da_torre >= self.altura_maxima {
            erros.push(format!(
                "Altura da torre ({:.1}m) deve ser menor que {:.1}m",
                empreendimento.altura_da_torre,
                self.altura_maxima
            ));
        }
        
        erros
    }

    fn nome(&self) -> &str {
        "Altura da Torre"
    }
}

/// Regra 2: Área total das torres deve ser inferior a 80% da área do terreno
#[derive(Debug, Clone)]
pub struct RegraAreaTorres {
    pub percentual_maximo: f64,
}

impl Default for RegraAreaTorres {
    fn default() -> Self {
        Self {
            percentual_maximo: 80.0,
        }
    }
}

impl Regra for RegraAreaTorres {
    fn validar(&self, empreendimento: &Empreendimento) -> Vec<String> {
        let mut erros = Vec::new();
        let percentual = empreendimento.percentual_area_torres();
        
        if percentual >= self.percentual_maximo {
            erros.push(format!(
                "Área das torres ({:.1}% do terreno) deve ser menor que {:.1}%",
                percentual,
                self.percentual_maximo
            ));
        }
        
        erros
    }

    fn nome(&self) -> &str {
        "Área das Torres"
    }
}

/// Regra 3: Para múltiplas torres, deve existir área de lazer com pelo menos 10% da área do terreno
#[derive(Debug, Clone)]
pub struct RegraAreaLazer {
    pub percentual_minimo: f64,
}

impl Default for RegraAreaLazer {
    fn default() -> Self {
        Self {
            percentual_minimo: 10.0,
        }
    }
}

impl Regra for RegraAreaLazer {
    fn validar(&self, empreendimento: &Empreendimento) -> Vec<String> {
        let mut erros = Vec::new();
        
        if empreendimento.numero_de_torres > 1 {
            match empreendimento.area_de_lazer {
                Some(area_lazer) => {
                    let percentual = (area_lazer / empreendimento.area_do_terreno) * 100.0;
                    if percentual < self.percentual_minimo {
                        erros.push(format!(
                            "Área de lazer ({:.1}% do terreno) deve ser pelo menos {:.1}% para múltiplas torres",
                            percentual,
                            self.percentual_minimo
                        ));
                    }
                }
                None => {
                    erros.push(format!(
                        "Área de lazer obrigatória para empreendimentos com múltiplas torres (mínimo {:.1}% do terreno)",
                        self.percentual_minimo
                    ));
                }
            }
        }
        
        erros
    }

    fn nome(&self) -> &str {
        "Área de Lazer"
    }
}

/// Regra customizada: Número máximo de torres
#[derive(Debug, Clone)]
pub struct RegraNumeroMaximoTorres {
    pub numero_maximo: u32,
}

impl Regra for RegraNumeroMaximoTorres {
    fn validar(&self, empreendimento: &Empreendimento) -> Vec<String> {
        let mut erros = Vec::new();
        
        if empreendimento.numero_de_torres > self.numero_maximo {
            erros.push(format!(
                "Número de torres ({}) excede o máximo permitido ({})",
                empreendimento.numero_de_torres,
                self.numero_maximo
            ));
        }
        
        erros
    }

    fn nome(&self) -> &str {
        "Número Máximo de Torres"
    }
}

/// Regra customizada: Altura limitada por número de torres
#[derive(Debug, Clone)]
pub struct RegraAlturaLimitadaPorTorres {
    pub limites: Vec<(u32, f64)>, // (número_máximo_torres, altura_máxima)
}

impl Regra for RegraAlturaLimitadaPorTorres {
    fn validar(&self, empreendimento: &Empreendimento) -> Vec<String> {
        let mut erros = Vec::new();
        
        for (num_torres, altura_max) in &self.limites {
            if empreendimento.numero_de_torres <= *num_torres {
                if empreendimento.altura_da_torre >= *altura_max {
                    erros.push(format!(
                        "Para {} torre(s), altura máxima é {:.1}m (atual: {:.1}m)",
                        empreendimento.numero_de_torres,
                        altura_max,
                        empreendimento.altura_da_torre
                    ));
                }
                break;
            }
        }
        
        erros
    }

    fn nome(&self) -> &str {
        "Altura Limitada por Número de Torres"
    }
}

/// Regra customizada: Área de lazer obrigatória
#[derive(Debug, Clone)]
pub struct RegraAreaLazerObrigatoria {
    pub percentual_minimo: f64,
}

impl Regra for RegraAreaLazerObrigatoria {
    fn validar(&self, empreendimento: &Empreendimento) -> Vec<String> {
        let mut erros = Vec::new();
        
        match empreendimento.area_de_lazer {
            Some(area_lazer) => {
                let percentual = (area_lazer / empreendimento.area_do_terreno) * 100.0;
                if percentual < self.percentual_minimo {
                    erros.push(format!(
                        "Área de lazer ({:.1}% do terreno) deve ser pelo menos {:.1}%",
                        percentual,
                        self.percentual_minimo
                    ));
                }
            }
            None => {
                erros.push(format!(
                    "Área de lazer obrigatória (mínimo {:.1}% do terreno)",
                    self.percentual_minimo
                ));
            }
        }
        
        erros
    }

    fn nome(&self) -> &str {
        "Área de Lazer Obrigatória"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn test_regra_altura_torre_valida() {
        let regra = RegraAlturaTorre::default();
        let empreendimento = criar_empreendimento_teste();
        let erros = regra.validar(&empreendimento);
        assert!(erros.is_empty());
    }

    #[test]
    fn test_regra_altura_torre_invalida() {
        let regra = RegraAlturaTorre::default();
        let mut empreendimento = criar_empreendimento_teste();
        empreendimento.altura_da_torre = 35.0;
        
        let erros = regra.validar(&empreendimento);
        assert_eq!(erros.len(), 1);
        assert!(erros[0].contains("35.0m"));
    }

    #[test]
    fn test_regra_area_torres_valida() {
        let regra = RegraAreaTorres::default();
        let empreendimento = criar_empreendimento_teste(); // 60% da área
        let erros = regra.validar(&empreendimento);
        assert!(erros.is_empty());
    }

    #[test]
    fn test_regra_area_torres_invalida() {
        let regra = RegraAreaTorres::default();
        let mut empreendimento = criar_empreendimento_teste();
        empreendimento.area_da_torre = 500.0; // 100% da área
        
        let erros = regra.validar(&empreendimento);
        assert_eq!(erros.len(), 1);
        assert!(erros[0].contains("100.0%"));
    }

    #[test]
    fn test_regra_area_lazer_valida() {
        let regra = RegraAreaLazer::default();
        let empreendimento = criar_empreendimento_teste(); // 15% de área de lazer
        let erros = regra.validar(&empreendimento);
        assert!(erros.is_empty());
    }

    #[test]
    fn test_regra_area_lazer_invalida() {
        let regra = RegraAreaLazer::default();
        let mut empreendimento = criar_empreendimento_teste();
        empreendimento.area_de_lazer = Some(50.0); // 5% da área
        
        let erros = regra.validar(&empreendimento);
        assert_eq!(erros.len(), 1);
        assert!(erros[0].contains("5.0%"));
    }

    #[test]
    fn test_regra_area_lazer_uma_torre() {
        let regra = RegraAreaLazer::default();
        let mut empreendimento = criar_empreendimento_teste();
        empreendimento.numero_de_torres = 1;
        empreendimento.area_de_lazer = None;
        
        let erros = regra.validar(&empreendimento);
        assert!(erros.is_empty()); // Uma torre não precisa de área de lazer
    }

    #[test]
    fn test_regra_numero_maximo_torres() {
        let regra = RegraNumeroMaximoTorres { numero_maximo: 5 };
        let mut empreendimento = criar_empreendimento_teste();
        empreendimento.numero_de_torres = 6;
        
        let erros = regra.validar(&empreendimento);
        assert_eq!(erros.len(), 1);
        assert!(erros[0].contains("6"));
        assert!(erros[0].contains("5"));
    }
}
